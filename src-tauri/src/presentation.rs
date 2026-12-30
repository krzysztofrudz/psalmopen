use crate::contracts::{
    AudienceSnapshot, LiveOrigin, OperatorBootstrap, OperatorSnapshot, OutputStatus,
    PresentationAction, PreviewState, PreviewTarget, QueueEdit, Slide,
};
use crate::library::StoredSong;

const DEMO: &[(&str, &str)] = &[
    ("Powitanie", "Witamy na spotkaniu"),
    (
        "Wprowadzenie",
        "Zatrzymajmy się na chwilę.\nPrzygotujmy się do wspólnego spotkania.",
    ),
    ("Zakończenie", "Dziękujemy za wspólny czas."),
];

const MAX_QUEUE_SLIDES: usize = 5000;
pub(crate) const SECTION_BREAK: &str = "\n---\n";

enum DetachedSource {
    Library(String),
    Draft,
    Removed,
}

struct Detached {
    source: DetachedSource,
    slides: Vec<Slide>,
}

pub struct Session {
    deck: Vec<Slide>,
    detached: Option<Detached>,
    library_request: u64,
    preview: Option<PreviewTarget>,
    preview_slides: Vec<Slide>,
    preview_request: u64,
    preview_revision: u64,
    live: u32,
    next_id: u32,
    playing: bool,
    frame_revision: u64,
    confirmed: bool,
    blackout: bool,
    revision: u64,
    output: OutputStatus,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            detached: None,
            library_request: 0,
            preview: Some(PreviewTarget::Queue { slide_id: 1 }),
            preview_slides: Vec::new(),
            preview_request: 0,
            preview_revision: 0,
            deck: DEMO
                .iter()
                .enumerate()
                .map(|(index, (title, text))| Slide {
                    id: index as u32 + 1,
                    entry: index as u32 + 1,
                    name: (*title).into(),
                    omitted: false,
                    title: (*title).into(),
                    text: (*text).into(),
                })
                .collect(),
            live: 1,
            next_id: DEMO.len() as u32 + 1,
            playing: true,
            frame_revision: 0,
            confirmed: false,
            blackout: false,
            revision: 0,
            output: OutputStatus::Stopped,
        }
    }
}

impl Session {
    pub fn deck(&self) -> &[Slide] {
        &self.deck
    }

    pub fn enqueue(&mut self, title: &str, verses: &[String]) -> Result<u32, &'static str> {
        let slides = stored_parts(title, verses, self.next_id)?;
        self.append(slides)
    }

    fn append(&mut self, slides: Vec<Slide>) -> Result<u32, &'static str> {
        if self.deck.len() + slides.len() > MAX_QUEUE_SLIDES {
            return Err("Queue full");
        }
        let first = self.next_id;
        self.next_id = next_id(first, slides.len())?;
        self.deck.extend(slides);
        self.revision += 1;
        Ok(first)
    }

    fn playback(&self) -> &[Slide] {
        self.detached
            .as_ref()
            .map_or(&self.deck, |playback| &playback.slides)
    }

    fn current(&self) -> &Slide {
        self.playback()
            .iter()
            .find(|slide| slide.id == self.live)
            .expect("live frame retained on removal")
    }

    fn adjacent(&self, previous: bool) -> Option<u32> {
        if !self.playing {
            return None;
        }
        let sequence = self.playback();
        let index = sequence.iter().position(|slide| slide.id == self.live)?;
        let next = if previous {
            sequence[..index].iter().rev().find(|s| !s.omitted)
        } else {
            sequence[index + 1..].iter().find(|s| !s.omitted)
        };
        next.map(|slide| slide.id)
    }

    pub fn operator(&self) -> OperatorSnapshot {
        let current = self.current();
        let index = || {
            self.playback()
                .iter()
                .position(|slide| slide.id == self.live)
                .expect("current slide in its sequence") as u32
        };
        let live_origin = match self.detached.as_ref().map(|value| &value.source) {
            None => LiveOrigin::Queue {
                entry: current.entry,
                slide_id: current.id,
            },
            Some(DetachedSource::Library(song_id)) => LiveOrigin::Library {
                song_id: song_id.clone(),
                index: index(),
            },
            Some(DetachedSource::Draft) => LiveOrigin::Draft { index: index() },
            Some(DetachedSource::Removed) => LiveOrigin::Removed,
        };
        OperatorSnapshot {
            revision: self.revision.to_string(),
            frame_revision: self.frame_revision.to_string(),
            live_slide: current.clone(),
            live_origin,
            can_previous: self.adjacent(true).is_some(),
            can_next: self.adjacent(false).is_some(),
            playing: self.playing,
            confirmed: self.confirmed,
            blackout: self.blackout,
            output: self.output,
            slide_count: self.deck.len() as u32,
        }
    }

    pub fn bootstrap(&self) -> OperatorBootstrap {
        OperatorBootstrap {
            deck: self.deck().to_vec(),
            state: self.operator(),
            preview: self.preview_state(),
            remaining_capacity: (MAX_QUEUE_SLIDES - self.deck.len()) as u32,
        }
    }

    pub fn begin_preview(&mut self) -> u64 {
        self.preview_request += 1;
        self.preview_request
    }

    pub fn select_preview(
        &mut self,
        request: u64,
        target: PreviewTarget,
        song: Option<StoredSong>,
    ) -> Result<Option<PreviewState>, &'static str> {
        if !self.preview_request_is_current(request) {
            return Ok(None);
        }
        if self.preview.as_ref() == Some(&target) {
            return Ok(Some(self.preview_state()));
        }
        match &target {
            PreviewTarget::Queue { slide_id } => {
                self.index(*slide_id)?;
                self.preview_slides.clear();
            }
            PreviewTarget::Library { song_id, index } => {
                if let Some(song) = song {
                    let slides = stored_parts(&song.title, &song.verses, 1)?;
                    slides.get(*index as usize).ok_or("Unknown library slide")?;
                    self.preview_slides = slides;
                } else {
                    if !self.previews_library(song_id) {
                        return Err("Cannot read stored song");
                    }
                    self.preview_slides
                        .get(*index as usize)
                        .ok_or("Unknown library slide")?;
                }
            }
        }
        self.preview = Some(target);
        self.preview_revision += 1;
        Ok(Some(self.preview_state()))
    }

    pub fn preview_request_is_current(&self, request: u64) -> bool {
        self.preview_request == request
    }

    pub fn previews_library(&self, id: &str) -> bool {
        matches!(&self.preview, Some(PreviewTarget::Library { song_id, .. }) if song_id == id)
    }

    fn preview_state(&self) -> PreviewState {
        PreviewState {
            revision: self.preview_revision(),
            target: self.preview.clone(),
            slides: self.preview_slides.clone(),
        }
    }

    pub fn preview_revision(&self) -> String {
        self.preview_revision.to_string()
    }

    pub fn preview_frame(&self) -> AudienceSnapshot {
        let slide = match &self.preview {
            Some(PreviewTarget::Queue { slide_id }) => {
                self.index(*slide_id).ok().map(|i| &self.deck[i])
            }
            Some(PreviewTarget::Library { index, .. }) => self.preview_slides.get(*index as usize),
            None => None,
        };
        AudienceSnapshot {
            revision: self.preview_revision(),
            blackout: slide.is_none(),
            slide: slide.cloned().unwrap_or_else(|| Slide {
                id: 0,
                entry: 0,
                omitted: false,
                name: String::new(),
                text: String::new(),
                title: String::new(),
            }),
        }
    }

    pub fn audience(&self) -> AudienceSnapshot {
        let mut slide = self.current().clone();
        // Omitting a part edits the queue, not the frame already on air.
        slide.omitted = false;
        AudienceSnapshot {
            revision: self.frame_revision.to_string(),
            slide,
            blackout: self.blackout || !self.playing,
        }
    }

    pub fn output(&self) -> OutputStatus {
        self.output
    }

    pub fn set_output(&mut self, output: OutputStatus) {
        if self.output != output {
            self.confirmed = false;
            self.output = output;
            self.revision += 1;
        }
    }

    pub fn acknowledge(&mut self, revision: &str) -> bool {
        if self.output != OutputStatus::Active
            || self.confirmed
            || revision != self.frame_revision.to_string()
        {
            return false;
        }
        self.confirmed = true;
        self.revision += 1;
        true
    }

    pub fn index(&self, id: u32) -> Result<usize, &'static str> {
        self.deck
            .iter()
            .position(|slide| slide.id == id)
            .ok_or("Unknown slide")
    }

    pub fn edit(&mut self, edit: QueueEdit) -> Result<(), &'static str> {
        match edit {
            QueueEdit::Remove { entry } => {
                if !self.deck.iter().any(|slide| slide.entry == entry) {
                    return Err("Unknown entry");
                }
                if self.detached.is_none() && self.current().entry == entry {
                    self.detached = Some(Detached {
                        source: DetachedSource::Removed,
                        slides: vec![self.current().clone()],
                    });
                }
                self.deck.retain(|slide| slide.entry != entry);
                if let Some(PreviewTarget::Queue { slide_id }) = &self.preview
                    && self.index(*slide_id).is_err()
                {
                    self.preview = None;
                    self.preview_revision += 1;
                }
            }
            QueueEdit::Text {
                title,
                body,
                scripture,
                split_on_blank_lines,
            } => {
                let slides = draft(&title, &body, scripture, split_on_blank_lines, self.next_id)?;
                self.append(slides)?;
                return Ok(());
            }
            QueueEdit::Rehearsal => {
                if self.deck.len() + 7 > MAX_QUEUE_SLIDES {
                    return Err("Queue full");
                }
                next_id(self.next_id, 7)?;
                self.enqueue(
                    "Nowy poranek",
                    &[
                        "Otwieramy okna przed świtem.".into(),
                        "Refren\nDziś jest miejsce na nadzieję.".into(),
                        "Na stole zostawiamy wolne miejsce.".into(),
                    ],
                )?;
                self.enqueue(
                    "Słowo na początek",
                    &["Dobrze, że jesteśmy tu razem.".into()],
                )?;
                self.edit(QueueEdit::Text {
                    title: "Kazn 3,1 · Biblia Gdańska".into(),
                    body:
                        "Każda rzecz ma swój czas, i każde przedsięwzięcie ma swój czas pod niebem."
                            .into(),
                    scripture: true,
                    split_on_blank_lines: false,
                })?;
                self.enqueue(
                    "Wspólna droga",
                    &[
                        "Idziemy obok siebie.".into(),
                        "Niech nikt nie zostaje w tyle.".into(),
                    ],
                )?;
            }
            QueueEdit::Repeat { id } => {
                if self.deck.len() >= MAX_QUEUE_SLIDES {
                    return Err("Queue full");
                }
                let mut slide = self.deck[self.index(id)?].clone();
                let end = self
                    .deck
                    .iter()
                    .rposition(|s| s.entry == slide.entry)
                    .ok_or("Unknown entry")?;
                slide.id = self.next_id;
                slide.omitted = false;
                self.next_id = next_id(self.next_id, 1)?;
                self.deck.insert(end + 1, slide);
            }
            QueueEdit::Omit { id } => {
                let index = self.index(id)?;
                self.deck[index].omitted = !self.deck[index].omitted;
            }
            QueueEdit::Move { id, target, whole } => {
                let from = self.index(id)?;
                let to = self.index(target)?;
                let entry = self.deck[from].entry;
                let other = self.deck[to].entry;
                if whole && entry != other {
                    let mut moved = Vec::new();
                    self.deck.retain(|s| {
                        if s.entry != entry {
                            return true;
                        }
                        moved.push(s.clone());
                        false
                    });
                    let at = if from < to {
                        self.deck.iter().rposition(|s| s.entry == other).unwrap() + 1
                    } else {
                        self.deck.iter().position(|s| s.entry == other).unwrap()
                    };
                    self.deck.splice(at..at, moved);
                } else if !whole && entry == other {
                    let slide = self.deck.remove(from);
                    self.deck.insert(to, slide);
                } else if !whole {
                    return Err("Different entries");
                }
            }
        }
        self.revision += 1;
        Ok(())
    }

    pub fn begin_library_play(&mut self) -> u64 {
        self.library_request += 1;
        self.library_request
    }

    pub fn library_request_is_current(&self, request: u64) -> bool {
        self.library_request == request
    }

    pub fn play_library(
        &mut self,
        request: u64,
        song_id: String,
        song: StoredSong,
        index: u32,
    ) -> Result<bool, &'static str> {
        if !self.library_request_is_current(request) {
            return Ok(false);
        }
        if let Some(playback) = &self.detached
            && matches!(&playback.source, DetachedSource::Library(id) if *id == song_id)
        {
            let id = playback
                .slides
                .get(index as usize)
                .ok_or("Unknown library slide")?
                .id;
            return Ok(self.commit(id, self.blackout, true));
        }
        let slides = stored_parts(&song.title, &song.verses, self.next_id)?;
        self.install(DetachedSource::Library(song_id), slides, index)
    }

    fn install(
        &mut self,
        source: DetachedSource,
        slides: Vec<Slide>,
        index: u32,
    ) -> Result<bool, &'static str> {
        let id = slides.get(index as usize).ok_or("Unknown part")?.id;
        self.next_id = next_id(self.next_id, slides.len())?;
        self.detached = Some(Detached { source, slides });
        Ok(self.commit(id, self.blackout, true))
    }

    pub fn apply(&mut self, action: PresentationAction) -> Result<bool, &'static str> {
        let (live, blackout, playing) = match action {
            PresentationAction::Draft {
                title,
                body,
                scripture,
                split_on_blank_lines,
                index,
            } => {
                let slides = draft(&title, &body, scripture, split_on_blank_lines, self.next_id)?;
                if let Some(playback) = &self.detached
                    && matches!(playback.source, DetachedSource::Draft)
                    && playback.slides.len() == slides.len()
                    && playback
                        .slides
                        .iter()
                        .zip(&slides)
                        .all(|(a, b)| a.title == b.title && a.text == b.text)
                {
                    let id = playback
                        .slides
                        .get(index as usize)
                        .ok_or("Unknown part")?
                        .id;
                    return Ok(self.commit(id, self.blackout, true));
                }
                return self.install(DetachedSource::Draft, slides, index);
            }
            PresentationAction::Publish { slide_id } => {
                if self.deck[self.index(slide_id)?].omitted {
                    return Err("Part omitted");
                }
                self.detached = None;
                (slide_id, self.blackout, true)
            }
            PresentationAction::Previous | PresentationAction::Next => {
                let Some(next) = self.adjacent(matches!(action, PresentationAction::Previous))
                else {
                    return Ok(false);
                };
                (next, self.blackout, true)
            }
            PresentationAction::Stop => {
                self.begin_library_play();
                (self.live, self.blackout, false)
            }
            PresentationAction::SetBlackout { enabled } => (self.live, enabled, self.playing),
            PresentationAction::Library { .. } => return Err("Library song not resolved"),
        };
        Ok(self.commit(live, blackout, playing))
    }

    fn commit(&mut self, live: u32, blackout: bool, playing: bool) -> bool {
        if (live, blackout, playing) == (self.live, self.blackout, self.playing) {
            return false;
        }
        (self.live, self.blackout, self.playing) = (live, blackout, playing);
        self.confirmed = false;
        self.frame_revision += 1;
        self.revision += 1;
        true
    }
}

fn next_id(first: u32, count: usize) -> Result<u32, &'static str> {
    first.checked_add(count as u32).ok_or("Slide limit reached")
}

fn stored_parts(title: &str, verses: &[String], first: u32) -> Result<Vec<Slide>, &'static str> {
    let parts: Vec<_> = verses
        .iter()
        .filter(|verse| !verse.trim().is_empty())
        .collect();
    if parts.is_empty() || parts.len() > MAX_QUEUE_SLIDES {
        return Err("Invalid stored song");
    }
    next_id(first, parts.len())?;
    Ok(parts
        .into_iter()
        .enumerate()
        .map(|(index, text)| Slide {
            id: first + index as u32,
            entry: first,
            name: title.into(),
            omitted: false,
            title: format!("{title} · {}", index + 1),
            text: text.clone(),
        })
        .collect())
}

pub fn draft_title(title: &str, body: &str) -> String {
    if title.trim().is_empty() {
        body.trim()
            .lines()
            .find(|line| !line.trim().is_empty() && line.trim() != SECTION_BREAK.trim())
            .unwrap_or_default()
            .trim()
            .chars()
            .take(64)
            .collect()
    } else {
        title.trim().to_owned()
    }
}

pub(crate) fn text_sections(body: &str, split_on_blank_lines: bool) -> Vec<String> {
    let body = body.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<_> = body
        .lines()
        .map(|line| if line.trim().is_empty() { "" } else { line })
        .collect();
    lines
        .split(|line| {
            line.trim() == SECTION_BREAK.trim() || (split_on_blank_lines && line.is_empty())
        })
        .map(|part| part.join("\n").trim().to_owned())
        .filter(|section| !section.is_empty())
        .collect()
}

pub fn draft(
    title: &str,
    body: &str,
    scripture: bool,
    split_on_blank_lines: bool,
    first: u32,
) -> Result<Vec<Slide>, &'static str> {
    if body.len() > 128 * 1024 || title.chars().count() > 160 || body.trim().is_empty() {
        return Err("Invalid text");
    }
    let name = draft_title(title, body);
    let sections = text_sections(body, split_on_blank_lines);
    if sections.is_empty() {
        return Err("Invalid text");
    }
    if sections.len() > MAX_QUEUE_SLIDES {
        return Err("Too many slides");
    }
    next_id(first, sections.len())?;
    let with_reference = scripture && !title.trim().is_empty();
    Ok(sections
        .into_iter()
        .enumerate()
        .map(|(index, section)| Slide {
            id: first + index as u32,
            entry: first,
            name: name.clone(),
            omitted: false,
            title: format!("{name} · {}", index + 1),
            text: if with_reference {
                format!("{section}\n\n{name}")
            } else {
                section
            },
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_queue_and_direct_play_use_identical_untitled_slides() {
        let long = "ą".repeat(370);
        let body =
            format!("  Łaska i pokój\r\nDruga linia\r\n\r\nDalszy tekst\r\n{long}\r\n---\r\nNext");
        let preview = draft("", &body, false, false, 1).unwrap();
        assert_eq!(preview.len(), 2);
        assert_eq!(preview[0].name, "Łaska i pokój");
        assert_eq!(
            preview[0].text,
            format!("Łaska i pokój\nDruga linia\n\nDalszy tekst\n{long}")
        );
        let mut session = Session::default();
        session
            .apply(PresentationAction::Draft {
                title: String::new(),
                body: body.clone(),
                scripture: false,
                split_on_blank_lines: false,
                index: 0,
            })
            .unwrap();
        assert_eq!(session.deck().len(), 3);
        assert_eq!(session.audience().slide.text, preview[0].text);
        let revision = session.audience().revision;
        session
            .edit(QueueEdit::Text {
                title: String::new(),
                body,
                scripture: false,
                split_on_blank_lines: false,
            })
            .unwrap();
        for (queued, expected) in session.deck()[3..].iter().zip(&preview) {
            assert_eq!(queued.text, expected.text);
            assert_eq!(queued.title, expected.title);
        }
        assert_eq!(session.audience().revision, revision);
        session.apply(PresentationAction::Next).unwrap();
        assert_eq!(session.audience().slide.text, preview[1].text);
        assert!(!session.operator().can_next);
        session
            .apply(PresentationAction::Publish { slide_id: 1 })
            .unwrap();
        assert_eq!(session.audience().slide.id, 1);
    }

    #[test]
    fn blank_lines_split_drafts_only_when_requested() {
        let body = "Pierwszy\r\n \r\nDrugi";
        let keep = draft("J 1,1", body, true, false, 1).unwrap();
        assert_eq!(keep.len(), 1);
        assert_eq!(keep[0].text, "Pierwszy\n\nDrugi\n\nJ 1,1");

        let split = draft("Song", body, false, true, 1).unwrap();
        assert_eq!(split.len(), 2);
        assert_eq!(split[0].text, "Pierwszy");
        assert_eq!(split[1].text, "Drugi");
    }

    #[test]
    fn consecutive_blank_lines_are_spacing_and_only_a_marker_starts_a_part() {
        let body = "First\r\n \r\n\r\nStill first\r\n---\r\nSecond\n\n\n\nLast";
        let slides = draft("Song", body, false, false, 1).unwrap();
        assert_eq!(slides.len(), 2);
        assert_eq!(slides[0].text, "First\n\n\nStill first");
        assert_eq!(slides[1].text, "Second\n\n\n\nLast");
        assert_eq!(draft("Song", body, true, true, 1).unwrap().len(), 4);
        assert!(draft("", "---\n---", false, false, 1).is_err());
    }

    #[test]
    fn a_blank_line_does_not_push_a_full_text_paragraph_off_the_slide() {
        let mut lines: Vec<_> = (1..=8).map(|index| format!("Line {index}")).collect();
        lines.insert(4, String::new());
        let body = lines.join("\n");
        let slides = draft("", &body, false, false, 1).unwrap();
        assert_eq!(slides.len(), 1);
        assert_eq!(slides[0].text, body);
    }

    #[test]
    fn removing_live_entry_keeps_the_frame_even_with_an_empty_queue() {
        let mut session = Session::default();
        session
            .edit(QueueEdit::Text {
                title: "J 1,1".into(),
                body: "Pierwszy\n\nDrugi".into(),
                scripture: true,
                split_on_blank_lines: true,
            })
            .unwrap();
        session
            .apply(PresentationAction::Publish { slide_id: 5 })
            .unwrap();
        session
            .apply(PresentationAction::SetBlackout { enabled: true })
            .unwrap();
        let before = session.audience();
        for entry in [4, 1, 2, 3] {
            session.edit(QueueEdit::Remove { entry }).unwrap();
            assert_eq!(session.audience().slide.id, before.slide.id);
            assert_eq!(session.audience().revision, before.revision);
            assert!(session.audience().blackout);
        }
        assert!(session.deck().is_empty());
        assert!(!session.apply(PresentationAction::Next).unwrap());
        session
            .apply(PresentationAction::SetBlackout { enabled: false })
            .unwrap();
        assert_eq!(session.audience().slide.text, "Drugi\n\nJ 1,1");
        let id = session.enqueue("New", &["Text".into()]).unwrap();
        assert!(id > 5);
        assert_eq!(session.operator().live_slide.id, 5);
        session
            .apply(PresentationAction::Publish { slide_id: id })
            .unwrap();
        assert_eq!(session.audience().slide.text, "Text");
    }

    #[test]
    fn invalid_drafts_are_non_destructive() {
        let mut session = Session::default();
        assert!(draft("", "  \r\n ", false, false, 1).is_err());
        assert!(
            session
                .apply(PresentationAction::Draft {
                    title: String::new(),
                    body: "one".into(),
                    scripture: false,
                    split_on_blank_lines: false,
                    index: 1,
                })
                .is_err()
        );
        assert_eq!(session.audience().slide.id, 1);
        assert_eq!(session.operator().revision, "0");
    }

    #[test]
    fn replaying_the_same_draft_part_keeps_its_frame_and_receipt() {
        let mut session = Session::default();
        let draft = |index| PresentationAction::Draft {
            title: "Test draft".into(),
            body: "One\n---\nTwo".into(),
            scripture: true,
            split_on_blank_lines: false,
            index,
        };
        assert!(session.apply(draft(0)).unwrap());
        session.set_output(OutputStatus::Active);
        assert!(session.acknowledge("1"));
        assert!(!session.apply(draft(0)).unwrap());
        assert!(session.operator().confirmed);
        let first = session.audience().slide.id;
        assert!(session.apply(draft(1)).unwrap());
        assert!(matches!(
            session.operator().live_origin,
            LiveOrigin::Draft { index: 1 }
        ));
        assert_eq!(session.audience().slide.id, first + 1);
        assert_eq!(session.audience().revision, "2");
    }

    #[test]
    fn rehearsal_reorders_groups_and_repeated_parts_without_publishing() {
        let mut session = Session::default();
        session.edit(QueueEdit::Rehearsal).unwrap();
        assert!(session.deck()[7].text.contains("Kazn 3,1"));
        session
            .apply(PresentationAction::Publish { slide_id: 5 })
            .unwrap();
        session.set_output(OutputStatus::Active);
        let before = session.audience();
        assert!(session.acknowledge(&before.revision));
        session.edit(QueueEdit::Repeat { id: 5 }).unwrap();
        session.edit(QueueEdit::Omit { id: 4 }).unwrap();
        session
            .edit(QueueEdit::Move {
                id: 5,
                target: 4,
                whole: false,
            })
            .unwrap();
        session
            .edit(QueueEdit::Move {
                id: 5,
                target: 1,
                whole: true,
            })
            .unwrap();
        assert_eq!(session.audience().revision, before.revision);
        assert_eq!(session.audience().slide.id, 5);
        assert!(session.operator().confirmed);
        session.apply(PresentationAction::Next).unwrap();
        assert_eq!(session.audience().slide.id, 6);
        session.apply(PresentationAction::Next).unwrap();
        assert_eq!(session.audience().slide.text, before.slide.text);
        assert_ne!(session.audience().slide.id, before.slide.id);
        session.apply(PresentationAction::Next).unwrap();
        assert_eq!(session.audience().slide.id, 1);
    }

    #[test]
    fn stale_frames_and_unmasking_after_stop_never_resume_output() {
        let mut session = Session::default();
        session.set_output(OutputStatus::Active);
        assert!(session.acknowledge("0"));
        session
            .apply(PresentationAction::SetBlackout { enabled: true })
            .unwrap();
        assert!(!session.acknowledge("0"));
        assert!(!session.operator().confirmed);
        session.apply(PresentationAction::Stop).unwrap();
        session
            .apply(PresentationAction::SetBlackout { enabled: false })
            .unwrap();
        assert!(session.audience().blackout);
        assert!(!session.operator().playing);
        session
            .apply(PresentationAction::Publish { slide_id: 2 })
            .unwrap();
        assert!(!session.audience().blackout);
    }

    #[test]
    fn invalid_actions_and_navigation_at_boundaries_do_not_change_revision() {
        let mut session = Session::default();
        assert_eq!(session.apply(PresentationAction::Previous), Ok(false));
        assert!(
            session
                .apply(PresentationAction::Publish { slide_id: 0 })
                .is_err()
        );
        assert_eq!(session.operator().revision, "0");
        session
            .apply(PresentationAction::Publish {
                slide_id: DEMO.len() as u32,
            })
            .unwrap();
        assert_eq!(session.apply(PresentationAction::Next), Ok(false));
        assert_eq!(session.operator().revision, "1");
    }

    #[test]
    fn queueing_a_song_keeps_live_and_blackout_until_explicit_publish() {
        let mut session = Session::default();
        session
            .apply(PresentationAction::SetBlackout { enabled: true })
            .unwrap();
        let before = session.audience();
        let id = session
            .enqueue("Próba", &["Część pierwsza.".into(), "Część druga.".into()])
            .unwrap();
        assert_eq!(session.audience().slide.id, before.slide.id);
        assert!(session.audience().blackout);
        assert_eq!(session.operator().slide_count, 5);
        session
            .apply(PresentationAction::Publish { slide_id: id })
            .unwrap();
        assert_eq!(session.audience().slide.text, "Część pierwsza.");
        assert!(session.audience().blackout);
    }

    #[test]
    fn keeps_long_drafts_and_stored_verses_on_single_slides() {
        let long = (0..17)
            .map(|_| "Zażółć gęślą jaźń")
            .collect::<Vec<_>>()
            .join("\n");
        let unbroken = "ł".repeat(400);
        let draft = draft("", &format!("{long}\n---\n{unbroken}"), false, false, 1).unwrap();
        assert_eq!(draft.len(), 2);
        assert_eq!(draft[0].text, long);
        assert_eq!(draft[1].text, unbroken);

        let mut session = Session::default();
        let first = session
            .enqueue("Song", &[long.clone(), unbroken.clone()])
            .unwrap();
        session
            .apply(PresentationAction::Publish { slide_id: first })
            .unwrap();
        assert_eq!(session.audience().slide.text, long);
        session.apply(PresentationAction::Next).unwrap();
        assert_eq!(session.audience().slide.text, unbroken);
        assert!(!session.operator().can_next);
    }

    #[test]
    fn reopening_preserves_the_latest_live_slide_beneath_blackout() {
        let mut session = Session::default();
        session.set_output(OutputStatus::Active);
        session
            .apply(PresentationAction::SetBlackout { enabled: true })
            .unwrap();
        session
            .apply(PresentationAction::Publish { slide_id: 2 })
            .unwrap();
        session.set_output(OutputStatus::Stopped);
        session.apply(PresentationAction::Next).unwrap();
        session.set_output(OutputStatus::Opening);
        assert_eq!(session.audience().slide.id, 3);
        assert!(session.audience().blackout);
        assert_eq!(
            session.apply(PresentationAction::SetBlackout { enabled: true }),
            Ok(false)
        );
        session
            .apply(PresentationAction::SetBlackout { enabled: false })
            .unwrap();
        assert_eq!(session.audience().slide.id, 3);
        assert!(!session.audience().blackout);
    }
}
