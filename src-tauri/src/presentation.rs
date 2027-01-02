use crate::contracts::{
    AudienceSnapshot, LiveOrigin, Occurrence, OperatorBootstrap, OperatorSnapshot, OutputStatus,
    PlaybackIdentity, PresentationAction, PreviewBinding, PreviewState, PreviewTarget, QueueEdit,
    Slide, SlidePage,
};
use crate::library::StoredSong;
use crate::limits;
use std::borrow::Cow;

const DEMO: &[(&str, &str)] = &[
    ("Powitanie", "Witamy na spotkaniu"),
    (
        "Wprowadzenie",
        "Zatrzymajmy się na chwilę.\nPrzygotujmy się do wspólnego spotkania.",
    ),
    ("Zakończenie", "Dziękujemy za wspólny czas."),
];

pub(crate) const SECTION_BREAK: &str = "\n---\n";

enum DetachedSource {
    Library(LibraryPlayback),
    Draft,
    Removed,
}

struct LibraryPlayback {
    identity: PlaybackIdentity,
    occurrences: Vec<Occurrence>,
}

impl LibraryPlayback {
    fn new(song_id: String, song: StoredSong) -> Self {
        Self {
            identity: PlaybackIdentity {
                song_id,
                revision: song.revision,
                arrangement: song.arrangement,
            },
            occurrences: song.occurrences,
        }
    }
}

struct Detached {
    source: DetachedSource,
    slides: Vec<Slide>,
}

pub struct Session {
    deck: Vec<Slide>,
    detached: Option<Detached>,
    publication: u64,
    preview: Option<PreviewTarget>,
    preview_slides: Vec<Slide>,
    missing_marker: Option<u8>,
    preview_library: Option<(u64, LibraryPlayback)>,
    preview_request: u64,
    preview_revision: u64,
    queue_revision: u64,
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
            publication: 0,
            preview: Some(PreviewTarget::Queue { slide_id: 1 }),
            preview_slides: Vec::new(),
            missing_marker: None,
            preview_library: None,
            preview_request: 0,
            preview_revision: 0,
            queue_revision: 0,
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

pub enum PreparedPreview {
    Selected(Option<PreviewState>),
    Read(PendingPreview),
}

pub struct PendingPreview {
    request: u64,
    pub id: i64,
    pub review: bool,
}

pub enum PreviewData {
    Stored(StoredSong),
    Review(crate::library::ReviewParts),
}

impl PendingPreview {
    pub fn current(&self, session: &Session) -> bool {
        session.preview_request_is_current(self.request)
    }

    pub fn finish(
        self,
        session: &mut Session,
        result: Result<PreviewData, String>,
    ) -> Result<Option<PreviewState>, String> {
        if !self.current(session) {
            return Ok(None);
        }
        let song_id = self.id.to_string();
        match result {
            Ok(PreviewData::Review(parts)) => session
                .review_preview(self.request, song_id, parts)
                .map_err(str::to_owned),
            Ok(PreviewData::Stored(song)) => session
                .select_preview(
                    self.request,
                    PreviewTarget::Library { song_id, index: 0 },
                    Some(song),
                )
                .map_err(str::to_owned),
            Err(error) if self.review || error == "arrangement-required" => Err(error),
            Err(_) => Err("Cannot read stored song".into()),
        }
    }
}

impl Session {
    pub fn prepare_preview(
        &mut self,
        target: PreviewTarget,
    ) -> Result<PreparedPreview, &'static str> {
        if let PreviewTarget::Review { song_id, index: 0 } = &target {
            let id = crate::library::song_id(song_id)?;
            return Ok(PreparedPreview::Read(PendingPreview {
                request: self.begin_preview(),
                id,
                review: true,
            }));
        }
        let request = self.begin_preview();
        if let PreviewTarget::Library { song_id, index } = target {
            if index != 0 {
                return Err("Stale preview");
            }
            return Ok(PreparedPreview::Read(PendingPreview {
                request,
                id: crate::library::song_id(&song_id)?,
                review: false,
            }));
        }
        self.select_preview(request, target, None)
            .map(PreparedPreview::Selected)
    }
    #[cfg(test)]
    pub fn deck(&self) -> &[Slide] {
        &self.deck
    }

    pub fn enqueue(&mut self, title: &str, verses: &[String]) -> Result<u32, &'static str> {
        let name = limits::title(title)?;
        let parts = stored_sections(verses);
        let cost = Cost::measure(name, parts.clone(), false, false)?;
        let next = self.reserve_queue(cost)?;
        let slides = materialize(name, parts, false, false, self.next_id, cost)?;
        Ok(self.append(slides, next))
    }

    fn reserve_queue(&mut self, cost: Cost) -> Result<u32, &'static str> {
        limits::add(self.deck.len(), cost.count, limits::SLIDES, "Queue full")?;
        let bytes = self.deck.iter().map(slide_bytes).sum();
        limits::add(bytes, cost.bytes, limits::QUEUE_BYTES, "Queue full")?;
        let next = next_id(self.next_id, cost.count)?;
        self.deck
            .try_reserve(cost.count)
            .map_err(|_| "Not enough memory")?;
        Ok(next)
    }

    fn append(&mut self, slides: Vec<Slide>, next: u32) -> u32 {
        let first = self.next_id;
        self.next_id = next;
        self.deck.extend(slides);
        self.revision += 1;
        self.queue_revision += 1;
        first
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
            Some(DetachedSource::Library(source)) => {
                let index = index();
                LiveOrigin::Library {
                    identity: source.identity.clone(),
                    index,
                    occurrence: source.occurrences[index as usize],
                }
            }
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
            queue_revision: self.queue_revision.to_string(),
            state: self.operator(),
            preview: self.preview_state(),
            remaining_capacity: (limits::SLIDES - self.deck.len()) as u32,
        }
    }

    pub fn slide_page(
        &self,
        preview: bool,
        revision: &str,
        offset: u32,
    ) -> Result<Option<SlidePage>, String> {
        let (current, slides) = if preview {
            (self.preview_revision, &self.preview_slides)
        } else {
            (self.queue_revision, &self.deck)
        };
        if revision != current.to_string() {
            return Ok(None);
        }
        crate::wire::page(
            slides
                .iter()
                .skip(offset as usize)
                .map(|slide| Ok(Cow::Borrowed(slide))),
            offset,
        )
        .map(Some)
    }

    pub fn begin_preview(&mut self) -> u64 {
        self.preview_request += 1;
        self.preview_request
    }

    pub fn review_preview(
        &mut self,
        request: u64,
        song_id: String,
        review: crate::library::ReviewParts,
    ) -> Result<Option<PreviewState>, &'static str> {
        if !self.preview_request_is_current(request) {
            return Ok(None);
        }
        self.preview_slides = stored_parts(&review.title, &review.parts, 1, 0)?;
        self.preview_library = None;
        self.missing_marker = review.missing_marker;
        self.preview = Some(PreviewTarget::Review { song_id, index: 0 });
        self.preview_revision += 1;
        Ok(Some(self.preview_state()))
    }

    fn current_review(&self, revision: &str) -> Result<(String, u32), &'static str> {
        match &self.preview {
            Some(PreviewTarget::Review { song_id, index })
                if revision == self.preview_revision() =>
            {
                Ok((song_id.clone(), *index))
            }
            _ => Err("Stale preview"),
        }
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
        let (target, replaced) = match target {
            PreviewTarget::Review { .. } => return Err("Stale preview"),
            PreviewTarget::ReviewPart { revision, index } => {
                let (song_id, _) = self.current_review(&revision)?;
                self.preview_slides
                    .get(index as usize)
                    .ok_or("Unknown library slide")?;
                (PreviewTarget::Review { song_id, index }, false)
            }
            PreviewTarget::AcceptParts { revision } => {
                let (song_id, index) = self.current_review(&revision)?;
                // Only this snapshot becomes publishable. The library row stays held.
                let mut occurrences = Vec::new();
                occurrences
                    .try_reserve_exact(self.preview_slides.len())
                    .map_err(|_| "Not enough memory")?;
                occurrences.extend((0..self.preview_slides.len()).map(|position| Occurrence {
                    order_position: position as u32,
                    slide_index: 0,
                }));
                self.preview_library = Some((
                    request,
                    LibraryPlayback {
                        identity: PlaybackIdentity {
                            song_id: song_id.clone(),
                            revision: format!("review-{request}"),
                            arrangement: None,
                        },
                        occurrences,
                    },
                ));
                (PreviewTarget::Library { song_id, index }, true)
            }
            PreviewTarget::Queue { slide_id } => {
                self.index(slide_id)?;
                self.preview_slides.clear();
                self.preview_library = None;
                (PreviewTarget::Queue { slide_id }, false)
            }
            PreviewTarget::Library { song_id, index } => {
                let song = song.ok_or("Cannot read stored song")?;
                let same = self.preview_library.as_ref().is_some_and(|(_, previous)| {
                    previous.identity.song_id == song_id
                        && previous.identity.revision == song.revision
                        && previous.identity.arrangement == song.arrangement
                });
                if same {
                    self.preview_slides
                        .get(index as usize)
                        .ok_or("Unknown library slide")?;
                } else {
                    self.preview_slides = stored_parts(&song.title, &song.verses, 1, index)?;
                    self.preview_library =
                        Some((request, LibraryPlayback::new(song_id.clone(), song)));
                }
                (PreviewTarget::Library { song_id, index }, !same)
            }
            PreviewTarget::LibraryPart { snapshot, index } => {
                let library = self.bound_preview(&snapshot, index)?;
                (
                    PreviewTarget::Library {
                        song_id: library.identity.song_id.clone(),
                        index,
                    },
                    false,
                )
            }
        };
        if !matches!(target, PreviewTarget::Review { .. }) {
            self.missing_marker = None;
        }
        if replaced || self.preview.as_ref() != Some(&target) {
            self.preview = Some(target);
            self.preview_revision += 1;
        }
        Ok(Some(self.preview_state()))
    }

    pub fn preview_request_is_current(&self, request: u64) -> bool {
        self.preview_request == request
    }

    fn bound_preview(&self, snapshot: &str, index: u32) -> Result<&LibraryPlayback, &'static str> {
        let (_, playback) = self
            .preview_library
            .as_ref()
            .filter(|(token, _)| snapshot == token.to_string())
            .ok_or("Stale preview")?;
        self.preview_slides
            .get(index as usize)
            .ok_or("Unknown library slide")?;
        Ok(playback)
    }

    fn preview_state(&self) -> PreviewState {
        PreviewState {
            missing_marker: self.missing_marker,
            revision: self.preview_revision(),
            target: self.preview.clone(),
            slide_count: self.preview_slides.len() as u32,
            library: self
                .preview_library
                .as_ref()
                .map(|(snapshot, library)| PreviewBinding {
                    snapshot: snapshot.to_string(),
                    identity: library.identity.clone(),
                }),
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
            Some(PreviewTarget::Library { index, .. } | PreviewTarget::Review { index, .. }) => {
                self.preview_slides.get(*index as usize)
            }
            _ => None,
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
                        slides: single_slide(self.current())?,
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
                let draft = Draft::new(&title, &body, scripture, split_on_blank_lines)?;
                let next = self.reserve_queue(draft.cost)?;
                let slides = draft.slides(self.next_id)?;
                self.append(slides, next);
                return Ok(());
            }
            QueueEdit::Rehearsal => {
                let packs = rehearsal()?;
                let cost = packs.iter().fold(Cost::default(), |mut total, pack| {
                    total.count += pack.cost.count;
                    total.bytes += pack.cost.bytes;
                    total
                });
                let next = self.reserve_queue(cost)?;
                let mut slides = Vec::new();
                slides
                    .try_reserve_exact(cost.count)
                    .map_err(|_| "Not enough memory")?;
                for pack in packs {
                    slides.extend(pack.slides(next_id(self.next_id, slides.len())?)?);
                }
                self.append(slides, next);
                return Ok(());
            }
            QueueEdit::Repeat { id } => {
                let index = self.index(id)?;
                let entry = self.deck[index].entry;
                let end = self
                    .deck
                    .iter()
                    .rposition(|s| s.entry == entry)
                    .ok_or("Unknown entry")?;
                let next = self.reserve_queue(Cost {
                    count: 1,
                    bytes: slide_bytes(&self.deck[index]),
                })?;
                let mut slide = copy_slide(&self.deck[index])?;
                slide.id = self.next_id;
                slide.omitted = false;
                self.deck.insert(end + 1, slide);
                self.next_id = next;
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
                    let start = self.deck.iter().position(|s| s.entry == entry).unwrap();
                    let end = self.deck.iter().rposition(|s| s.entry == entry).unwrap() + 1;
                    if from < to {
                        let destination = self.deck.iter().rposition(|s| s.entry == other).unwrap();
                        self.deck[start..=destination].rotate_left(end - start);
                    } else {
                        let destination = self.deck.iter().position(|s| s.entry == other).unwrap();
                        self.deck[destination..end].rotate_right(end - start);
                    }
                } else if !whole && entry == other {
                    let slide = self.deck.remove(from);
                    self.deck.insert(to, slide);
                } else if !whole {
                    return Err("Different entries");
                }
            }
        }
        self.revision += 1;
        self.queue_revision += 1;
        Ok(())
    }

    pub fn begin_publication(&mut self) -> u64 {
        self.publication = self
            .publication
            .checked_add(1)
            .expect("publication generations exhausted");
        self.publication
    }

    pub fn publication_is_current(&self, request: u64) -> bool {
        self.publication == request
    }

    pub fn complete_publication(
        &mut self,
        request: Option<u64>,
        commit: impl FnOnce(&mut Self) -> Result<bool, String>,
    ) -> Result<Option<bool>, String> {
        if request.is_some_and(|request| !self.publication_is_current(request)) {
            return Ok(None);
        }
        commit(self).map(Some)
    }

    #[cfg(test)]
    pub fn begin_library_play(&mut self) -> u64 {
        self.begin_publication()
    }

    pub fn play_library(
        &mut self,
        request: u64,
        song_id: String,
        song: StoredSong,
        index: u32,
    ) -> Result<bool, &'static str> {
        if !self.publication_is_current(request) {
            return Ok(false);
        }
        let name = limits::title(&song.title)?;
        let parts = stored_sections(&song.verses);
        let cost = Cost::measure(name, parts.clone(), false, false)?;
        if index as usize >= cost.count {
            return Err("Unknown library slide");
        }
        let identity = PlaybackIdentity {
            song_id: song_id.clone(),
            revision: song.revision.clone(),
            arrangement: song.arrangement.clone(),
        };
        if let Some(id) = self.active_library_slide(&identity, index) {
            return Ok(self.commit(id, self.blackout, true));
        }
        let slides = materialize(name, parts, false, false, self.next_id, cost)?;
        self.install(
            DetachedSource::Library(LibraryPlayback::new(song_id, song)),
            slides,
            index,
        )
    }

    fn active_library_slide(&self, identity: &PlaybackIdentity, index: u32) -> Option<u32> {
        let detached = self.detached.as_ref()?;
        match &detached.source {
            DetachedSource::Library(playback) if playback.identity == *identity => {
                detached.slides.get(index as usize).map(|slide| slide.id)
            }
            _ => None,
        }
    }

    pub fn enqueue_preview(&mut self, song_id: &str, snapshot: &str) -> Result<u32, &'static str> {
        if self.bound_preview(snapshot, 0)?.identity.song_id != song_id {
            return Err("Stale preview");
        }
        let next = self.reserve_queue(Cost {
            count: self.preview_slides.len(),
            bytes: self.preview_slides.iter().map(slide_bytes).sum(),
        })?;
        let slides = self.copy_preview_slides()?;
        Ok(self.append(slides, next))
    }

    fn copy_preview_slides(&self) -> Result<Vec<Slide>, &'static str> {
        next_id(self.next_id, self.preview_slides.len())?;
        let mut slides = Vec::new();
        slides
            .try_reserve_exact(self.preview_slides.len())
            .map_err(|_| "Not enough memory")?;
        for (index, slide) in self.preview_slides.iter().enumerate() {
            slides.push(Slide {
                id: self.next_id + index as u32,
                entry: self.next_id,
                ..copy_slide(slide)?
            });
        }
        Ok(slides)
    }

    fn play_preview_part(&mut self, snapshot: &str, index: u32) -> Result<bool, &'static str> {
        let library = self.bound_preview(snapshot, index)?;
        if let Some(id) = self.active_library_slide(&library.identity, index) {
            return Ok(self.commit(id, self.blackout, true));
        }
        let slides = self.copy_preview_slides()?;
        let mut occurrences = Vec::new();
        occurrences
            .try_reserve_exact(library.occurrences.len())
            .map_err(|_| "Not enough memory")?;
        occurrences.extend_from_slice(&library.occurrences);
        let playback = LibraryPlayback {
            identity: library.identity.clone(),
            occurrences,
        };
        self.install(DetachedSource::Library(playback), slides, index)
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

    #[cfg(test)]
    pub fn apply(&mut self, action: PresentationAction) -> Result<bool, &'static str> {
        if !matches!(action, PresentationAction::SetBlackout { .. }) {
            self.begin_publication();
        }
        self.apply_accepted(action)
    }

    pub fn apply_accepted(&mut self, action: PresentationAction) -> Result<bool, &'static str> {
        let action = match action {
            PresentationAction::PublishPreview { revision } => {
                if revision != self.preview_revision() {
                    return Err("Stale preview");
                }
                match &self.preview {
                    Some(PreviewTarget::Queue { slide_id }) => PresentationAction::Publish {
                        slide_id: *slide_id,
                    },
                    Some(PreviewTarget::Library { index, .. }) => {
                        let (token, _) = self.preview_library.as_ref().ok_or("Stale preview")?;
                        return self.play_preview_part(&token.to_string(), *index);
                    }
                    _ => return Err("Stale preview"),
                }
            }
            action => action,
        };
        let (live, blackout, playing) = match action {
            PresentationAction::Draft {
                title,
                body,
                scripture,
                split_on_blank_lines,
                index,
            } => {
                let draft = Draft::new(&title, &body, scripture, split_on_blank_lines)?;
                if index as usize >= draft.cost.count {
                    return Err("Unknown part");
                }
                let slides = draft.slides(self.next_id)?;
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
            PresentationAction::Stop => (self.live, self.blackout, false),
            PresentationAction::SetBlackout { enabled } => (self.live, enabled, self.playing),
            PresentationAction::Library { .. } => return Err("Library song not resolved"),
            PresentationAction::LibraryPart { snapshot, index } => {
                return self.play_preview_part(&snapshot, index);
            }
            PresentationAction::PublishPreview { .. } => {
                unreachable!("Preview target resolved above")
            }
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
    let count = u32::try_from(count).map_err(|_| "Slide limit reached")?;
    first.checked_add(count).ok_or("Slide limit reached")
}

fn slide_bytes(slide: &Slide) -> usize {
    slide.name.len() + slide.title.len() + slide.text.len()
}

pub(crate) fn copy_slide(slide: &Slide) -> Result<Slide, &'static str> {
    #[cfg(test)]
    SLIDE_COPIES.with(|count| count.set(count.get() + 1));
    Ok(Slide {
        name: limits::copy(&slide.name)?,
        title: limits::copy(&slide.title)?,
        text: limits::copy(&slide.text)?,
        ..*slide
    })
}

fn single_slide(slide: &Slide) -> Result<Vec<Slide>, &'static str> {
    let mut slides = Vec::new();
    slides
        .try_reserve_exact(1)
        .map_err(|_| "Not enough memory")?;
    slides.push(copy_slide(slide)?);
    Ok(slides)
}

fn stored_sections(verses: &[String]) -> impl Iterator<Item = &str> + Clone {
    verses.iter().map(String::as_str)
}

fn stored_parts(
    title: &str,
    verses: &[String],
    first: u32,
    index: u32,
) -> Result<Vec<Slide>, &'static str> {
    let name = limits::title(title)?;
    let parts = stored_sections(verses);
    let cost = Cost::measure(name, parts.clone(), false, false)?;
    if index as usize >= cost.count {
        return Err("Unknown library slide");
    }
    materialize(name, parts, false, false, first, cost)
}

pub fn draft_title<'a>(title: &'a str, body: &'a str) -> &'a str {
    if title.trim().is_empty() {
        let line = body
            .split(['\r', '\n'])
            .find(|line| !line.trim().is_empty() && line.trim() != SECTION_BREAK.trim())
            .unwrap_or_default()
            .trim();
        let end = line
            .char_indices()
            .nth(64)
            .map_or(line.len(), |(offset, _)| offset);
        &line[..end]
    } else {
        title.trim()
    }
}

fn sections(mut remaining: &str, split: bool) -> impl Iterator<Item = &str> + Clone {
    std::iter::from_fn(move || {
        loop {
            if remaining.is_empty() {
                return None;
            }
            let mut end = 0;
            let mut rest = "";
            for line in remaining.split_inclusive('\n') {
                let trimmed = line.trim();
                if trimmed == SECTION_BREAK.trim() || (split && trimmed.is_empty()) {
                    rest = &remaining[end + line.len()..];
                    break;
                }
                end += line.len();
            }
            let part = remaining[..end].trim();
            remaining = rest;
            if !part.is_empty() {
                return Some(part);
            }
        }
    })
}

fn normalize(body: &str) -> Result<Cow<'_, str>, &'static str> {
    if body.len() > limits::TEXT_BYTES {
        return Err("Text exceeds 128 KiB");
    }
    if !body.contains('\r') {
        return Ok(Cow::Borrowed(body));
    }
    let mut normalized = String::new();
    normalized
        .try_reserve_exact(body.len())
        .map_err(|_| "Not enough memory")?;
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\r' {
            normalized.push(c);
        } else if chars.peek() != Some(&'\n') {
            normalized.push('\n');
        }
    }
    Ok(Cow::Owned(normalized))
}

fn clean_lines(part: &str) -> impl Iterator<Item = &str> {
    part.split_inclusive('\n')
        .map(|line| if line.trim().is_empty() { "\n" } else { line })
}

pub(crate) fn text_sections(body: &str, split: bool) -> Result<Vec<String>, &'static str> {
    let body = normalize(body)?;
    let parts = sections(&body, split);
    let count = parts.clone().take(limits::SLIDES + 1).count();
    if count == 0 || count > limits::SLIDES {
        return Err("Invalid number of lyric slides");
    }
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| "Not enough memory")?;
    for part in parts {
        result.push(slide_text(part, None, true)?);
    }
    Ok(result)
}

#[derive(Clone, Copy, Default)]
struct Cost {
    count: usize,
    bytes: usize,
}

impl Cost {
    fn measure<'a>(
        name: &str,
        parts: impl Iterator<Item = &'a str>,
        reference: bool,
        clean: bool,
    ) -> Result<Self, &'static str> {
        let mut cost = Self::default();
        let mut lyrics = 0;
        for part in parts {
            if part.trim().is_empty() {
                return Err("Invalid stored song");
            }
            cost.count = limits::add(cost.count, 1, limits::SLIDES, "Too many slides")?;
            lyrics = limits::add(
                lyrics,
                part.len(),
                limits::TEXT_BYTES,
                "Lyrics exceed 128 KiB",
            )?;
            let numbered = name.len() + " · ".len() + cost.count.ilog10() as usize + 1;
            let body = if clean {
                clean_lines(part).map(str::len).sum::<usize>()
            } else {
                part.len()
            };
            let body = body + if reference { 2 + name.len() } else { 0 };
            cost.bytes = limits::add(
                cost.bytes,
                name.len() + numbered + body,
                limits::SONG_BYTES,
                "Materialized song exceeds 8 MiB",
            )?;
        }
        if cost.count == 0 {
            return Err("Invalid text");
        }
        Ok(cost)
    }
}

fn slide_text(part: &str, reference: Option<&str>, clean: bool) -> Result<String, &'static str> {
    if !clean {
        return limits::copy(part);
    }
    let mut text = String::new();
    let length =
        clean_lines(part).map(str::len).sum::<usize>() + reference.map_or(0, |name| 2 + name.len());
    text.try_reserve_exact(length)
        .map_err(|_| "Not enough memory")?;
    for line in clean_lines(part) {
        text.push_str(line);
    }
    if let Some(name) = reference {
        text.push_str("\n\n");
        text.push_str(name);
    }
    Ok(text)
}

#[cfg(test)]
thread_local! {
    static SLIDE_COPIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn materialize<'a>(
    name: &str,
    parts: impl Iterator<Item = &'a str>,
    reference: bool,
    clean: bool,
    first: u32,
    cost: Cost,
) -> Result<Vec<Slide>, &'static str> {
    next_id(first, cost.count)?;
    let mut slides = Vec::new();
    slides
        .try_reserve_exact(cost.count)
        .map_err(|_| "Not enough memory")?;
    for (index, part) in parts.enumerate() {
        slides.push(make_slide(name, part, index, first, reference, clean)?);
    }
    Ok(slides)
}

fn make_slide(
    name: &str,
    part: &str,
    index: usize,
    first: u32,
    reference: bool,
    clean: bool,
) -> Result<Slide, &'static str> {
    use std::fmt::Write;
    #[cfg(test)]
    SLIDE_COPIES.with(|count| count.set(count.get() + 1));
    let number = index + 1;
    let mut title = String::new();
    title
        .try_reserve_exact(name.len() + " · ".len() + number.ilog10() as usize + 1)
        .map_err(|_| "Not enough memory")?;
    write!(title, "{name} · {number}").expect("writing to a String");
    Ok(Slide {
        id: first + index as u32,
        entry: first,
        name: limits::copy(name)?,
        omitted: false,
        title,
        text: slide_text(part, reference.then_some(name), clean)?,
    })
}

struct Draft<'a> {
    name: &'a str,
    body: Cow<'a, str>,
    split: bool,
    reference: bool,
    cost: Cost,
}

impl<'a> Draft<'a> {
    fn new(
        title: &'a str,
        body: &'a str,
        scripture: bool,
        split: bool,
    ) -> Result<Self, &'static str> {
        let name = limits::title(draft_title(title, body))?;
        let body = normalize(body)?;
        let reference = scripture && !title.trim().is_empty();
        let cost = Cost::measure(name, sections(&body, split), reference, true)?;
        Ok(Self {
            name,
            body,
            split,
            reference,
            cost,
        })
    }

    fn slides(&self, first: u32) -> Result<Vec<Slide>, &'static str> {
        materialize(
            self.name,
            sections(&self.body, self.split),
            self.reference,
            true,
            first,
            self.cost,
        )
    }
}

fn rehearsal() -> Result<[Draft<'static>; 4], &'static str> {
    Ok([
        Draft::new(
            "Nowy poranek",
            "Otwieramy okna przed świtem.\n---\nRefren\nDziś jest miejsce na nadzieję.\n---\nNa stole zostawiamy wolne miejsce.",
            false,
            false,
        )?,
        Draft::new(
            "Słowo na początek",
            "Dobrze, że jesteśmy tu razem.",
            false,
            false,
        )?,
        Draft::new(
            "Kazn 3,1 · Biblia Gdańska",
            "Każda rzecz ma swój czas, i każde przedsięwzięcie ma swój czas pod niebem.",
            true,
            false,
        )?,
        Draft::new(
            "Wspólna droga",
            "Idziemy obok siebie.\n---\nNiech nikt nie zostaje w tyle.",
            false,
            false,
        )?,
    ])
}

#[cfg(test)]
pub fn draft(
    title: &str,
    body: &str,
    scripture: bool,
    split_on_blank_lines: bool,
    first: u32,
) -> Result<Vec<Slide>, &'static str> {
    Draft::new(title, body, scripture, split_on_blank_lines)?.slides(first)
}

pub fn draft_page(
    title: &str,
    body: &str,
    scripture: bool,
    split: bool,
    offset: u32,
) -> Result<SlidePage, String> {
    let draft = Draft::new(title, body, scripture, split)?;
    let parts = sections(&draft.body, draft.split)
        .enumerate()
        .skip(offset as usize);
    crate::wire::page(
        parts.map(|(index, part)| {
            make_slide(draft.name, part, index, 1, draft.reference, true).map(Cow::Owned)
        }),
        offset,
    )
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
    impl Session {
        pub(crate) fn fill_queue(&mut self, remaining: usize) {
            let overhead = Cost::measure("Q", std::iter::once("x"), false, false)
                .unwrap()
                .bytes
                - 1;
            let mut bytes =
                limits::QUEUE_BYTES - remaining - self.deck.iter().map(slide_bytes).sum::<usize>();
            while bytes > 0 {
                let mut size = bytes.min(limits::TEXT_BYTES + overhead);
                if bytes > size && bytes - size <= overhead {
                    size -= overhead;
                }
                self.enqueue("Q", &["\u{1}".repeat(size - overhead)])
                    .unwrap();
                bytes -= size;
            }
        }
    }

    #[test]
    fn repeat_preflights_the_byte_budget_before_copying() {
        let mut session = Session::default();
        let cost = slide_bytes(&session.deck[0]);
        session.fill_queue(cost);
        session.edit(QueueEdit::Repeat { id: 1 }).unwrap();
        assert_eq!(
            session.deck.iter().map(slide_bytes).sum::<usize>(),
            limits::QUEUE_BYTES
        );
        let copies = SLIDE_COPIES.with(|count| count.get());
        let before = (session.next_id, session.revision, session.deck.len());
        assert_eq!(session.edit(QueueEdit::Repeat { id: 1 }), Err("Queue full"));
        assert_eq!(
            (session.next_id, session.revision, session.deck.len()),
            before
        );
        assert_eq!(SLIDE_COPIES.with(|count| count.get()), copies);
    }

    #[test]
    fn rehearsal_fits_exactly_or_leaves_the_entire_session_intact() {
        let bytes = rehearsal()
            .unwrap()
            .iter()
            .map(|pack| pack.cost.bytes)
            .sum::<usize>();
        let mut session = Session::default();
        session.fill_queue(bytes);
        let start = session.next_id;
        session.edit(QueueEdit::Rehearsal).unwrap();
        assert_eq!(session.next_id, start + 7);
        assert_eq!(
            session.deck.iter().map(slide_bytes).sum::<usize>(),
            limits::QUEUE_BYTES
        );

        let mut session = Session::default();
        session.fill_queue(bytes - 1);
        session.set_output(OutputStatus::Active);
        assert!(session.acknowledge("0"));
        let before = serde_json::to_value(session.bootstrap()).unwrap();
        let next = session.next_id;
        let copies = SLIDE_COPIES.with(|count| count.get());
        assert_eq!(session.edit(QueueEdit::Rehearsal), Err("Queue full"));
        assert_eq!(serde_json::to_value(session.bootstrap()).unwrap(), before);
        assert_eq!(session.next_id, next);
        assert_eq!(SLIDE_COPIES.with(|count| count.get()), copies);
    }

    #[test]
    fn oversized_title_is_rejected_before_copying_slides() {
        let mut session = Session::default();
        let title = "x".repeat(1024 * 1024);
        let before = (
            session.next_id,
            session.revision,
            SLIDE_COPIES.with(|count| count.get()),
        );
        assert!(session.enqueue(&title, &vec!["verse".into(); 512]).is_err());
        assert_eq!(
            (
                session.next_id,
                session.revision,
                SLIDE_COPIES.with(|count| count.get())
            ),
            before
        );
    }

    #[test]
    fn scripture_cost_counts_repeated_titles_and_references_before_materializing() {
        let title = "🎵".repeat(160);
        let mut count = 0;
        let mut bytes = 0;
        for number in 1_usize.. {
            let cost = 3 * title.len() + " · ".len() + number.ilog10() as usize + 1 + 3;
            if bytes + cost > limits::SONG_BYTES {
                break;
            }
            bytes += cost;
            count += 1;
        }
        let mut body = "x\n\n".repeat(count - 1);
        body.push_str(&"x".repeat(limits::SONG_BYTES - bytes + 1));
        let exact = Draft::new(&title, &body, true, true).unwrap();
        assert_eq!(exact.cost.bytes, limits::SONG_BYTES);
        assert_eq!(
            exact
                .slides(1)
                .unwrap()
                .iter()
                .map(slide_bytes)
                .sum::<usize>(),
            limits::SONG_BYTES
        );
        let copies = SLIDE_COPIES.with(|count| count.get());
        let mut session = Session::default();
        body.push('x');
        assert_eq!(
            session.edit(QueueEdit::Text {
                title,
                body,
                scripture: true,
                split_on_blank_lines: true
            }),
            Err("Materialized song exceeds 8 MiB")
        );
        assert_eq!(SLIDE_COPIES.with(|count| count.get()), copies);
    }

    #[test]
    fn full_queue_bootstrap_and_pages_fit_the_wire_limit() {
        let mut session = Session::default();
        session.fill_queue(0);
        let first = session.bootstrap();
        assert!(serde_json::to_vec(&first).unwrap().len() <= crate::wire::LIMIT);
        let mut offset = 0;
        loop {
            let page = session
                .slide_page(false, &first.queue_revision, offset)
                .unwrap()
                .unwrap();
            assert!(serde_json::to_vec(&page).unwrap().len() <= crate::wire::LIMIT);
            for (relative, slide) in page.slides.iter().enumerate() {
                let expected = &session.deck[offset as usize + relative];
                assert_eq!(slide.id, expected.id);
                assert_eq!(slide.text, expected.text);
            }
            match page.next_offset {
                Some(next) => offset = next,
                None => {
                    assert_eq!(offset as usize + page.slides.len(), session.deck.len());
                    break;
                }
            }
        }
        session.apply(PresentationAction::Next).unwrap();
        assert!(
            session
                .slide_page(false, &first.queue_revision, 0)
                .unwrap()
                .is_some()
        );
        session.edit(QueueEdit::Omit { id: 1 }).unwrap();
        assert!(
            session
                .slide_page(false, &first.queue_revision, 0)
                .unwrap()
                .is_none()
        );
    }
}
