use crate::contracts::{
    AudienceSnapshot, OperatorSnapshot, OutputStatus, PresentationAction, QueueEdit, Slide,
};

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

pub struct Session {
    deck: Vec<Slide>,
    detached: Vec<Slide>,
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
            detached: Vec::new(),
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
        let parts: Vec<_> = verses
            .iter()
            .map(String::as_str)
            .filter(|verse| !verse.trim().is_empty())
            .collect();
        if parts.is_empty() || self.deck.len() + parts.len() > MAX_QUEUE_SLIDES {
            return Err("Song is empty or the presentation queue is full");
        }
        let first = self.next_id;
        self.next_id += parts.len() as u32;
        self.deck
            .extend(parts.into_iter().enumerate().map(|(index, text)| Slide {
                id: first + index as u32,
                entry: first,
                name: title.into(),
                omitted: false,
                title: format!("{title} · {}", index + 1),
                text: text.to_owned(),
            }));
        self.revision += 1;
        Ok(first)
    }

    fn playback(&self) -> &[Slide] {
        if self.detached.is_empty() {
            &self.deck
        } else {
            &self.detached
        }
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
        OperatorSnapshot {
            revision: self.revision.to_string(),
            live_slide: self.current().clone(),
            can_previous: self.adjacent(true).is_some(),
            can_next: self.adjacent(false).is_some(),
            playing: self.playing,
            confirmed: self.confirmed,
            blackout: self.blackout,
            output: self.output,
            slide_count: self.deck.len() as u32,
        }
    }

    pub fn audience(&self) -> AudienceSnapshot {
        AudienceSnapshot {
            revision: self.frame_revision.to_string(),
            slide: self.current().clone(),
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
                if self.detached.is_empty() && self.current().entry == entry {
                    self.detached = vec![self.current().clone()];
                }
                self.deck.retain(|slide| slide.entry != entry);
            }
            QueueEdit::Text {
                title,
                body,
                scripture,
                split_on_blank_lines,
            } => {
                let slides = draft(&title, &body, scripture, split_on_blank_lines, self.next_id)?;
                if self.deck.len() + slides.len() > MAX_QUEUE_SLIDES {
                    return Err("Queue full");
                }
                self.next_id += slides.len() as u32;
                self.deck.extend(slides);
            }
            QueueEdit::Rehearsal => {
                if self.deck.len() + 7 > MAX_QUEUE_SLIDES {
                    return Err("Queue full");
                }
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
                self.next_id += 1;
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
                let id = slides.get(index as usize).ok_or("Unknown draft slide")?.id;
                self.next_id += slides.len() as u32;
                self.detached = slides;
                (id, self.blackout, true)
            }
            PresentationAction::Publish { slide_id } => {
                if self.deck[self.index(slide_id)?].omitted {
                    return Err("Part omitted");
                }
                self.detached.clear();
                (slide_id, self.blackout, true)
            }
            PresentationAction::Previous | PresentationAction::Next => {
                let Some(next) = self.adjacent(matches!(action, PresentationAction::Previous))
                else {
                    return Ok(false);
                };
                (next, self.blackout, true)
            }
            PresentationAction::Stop => (self.live, self.blackout, false),
            PresentationAction::SetBlackout { enabled } => (self.live, enabled, self.playing),
        };
        if (live, blackout, playing) == (self.live, self.blackout, self.playing) {
            return Ok(false);
        }
        (self.live, self.blackout, self.playing) = (live, blackout, playing);
        self.confirmed = false;
        self.frame_revision += 1;
        self.revision += 1;
        Ok(true)
    }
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
    fn rehearsal_reorders_groups_and_repeated_parts_without_publishing() {
        let mut session = Session::default();
        session.edit(QueueEdit::Rehearsal).unwrap();
        assert!(session.deck()[7].text.contains("Kazn 3,1"));
        session
            .apply(PresentationAction::Publish { slide_id: 5 })
            .unwrap();
        let before = session.audience();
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
