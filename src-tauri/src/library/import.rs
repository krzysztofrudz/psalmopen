use super::adapt;
use crate::contracts::SongReview;
use crate::limits;
use psalmopen::{
    json_text::{self, Error as TextError},
    song::Music,
};
use serde::{
    Deserialize, Deserializer,
    de::{Error, SeqAccess, Visitor},
};
use serde_json::value::RawValue;
use std::{borrow::Cow, fmt};

pub const SAMPLE: &str = include_str!("sample.json");

#[cfg(test)]
#[path = "tests_videopsalm.rs"]
mod tests_videopsalm;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Songbook<'a> {
    #[serde(borrow)]
    text: &'a RawValue,
    #[serde(borrow)]
    songs: &'a RawValue,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SourceSong<'a> {
    #[serde(borrow)]
    text: &'a RawValue,
    #[serde(rename = "ID", default, borrow)]
    number: Option<&'a RawValue>,
    #[serde(default, borrow)]
    guid: Option<&'a RawValue>,
    #[serde(default, borrow)]
    author: Option<&'a RawValue>,
    #[serde(default, borrow)]
    composer: Option<&'a RawValue>,
    #[serde(default, borrow)]
    copyright: Option<&'a RawValue>,
    #[serde(rename = "CCLI", default, borrow)]
    ccli: Option<&'a RawValue>,
    #[serde(default, borrow, deserialize_with = "present_raw")]
    verse_order: Option<&'a RawValue>,
    #[serde(default, borrow, deserialize_with = "present_raw")]
    verse_sequence: Option<&'a RawValue>,
    #[serde(default, borrow, deserialize_with = "present_raw")]
    sequence: Option<&'a RawValue>,
    #[serde(borrow)]
    verses: &'a RawValue,
    #[serde(default, borrow, deserialize_with = "present_raw")]
    key: Option<&'a RawValue>,
    #[serde(default, borrow, deserialize_with = "present_raw")]
    capo: Option<&'a RawValue>,
}

fn present_raw<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<&'de RawValue>, D::Error> {
    <&RawValue>::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
struct Verse<'a> {
    #[serde(rename = "ID", default, borrow, deserialize_with = "present_raw")]
    id: Option<&'a RawValue>,
    #[serde(rename = "Tag", default, borrow, deserialize_with = "present_raw")]
    tag: Option<&'a RawValue>,
    #[serde(rename = "Text", default, borrow)]
    text: Option<&'a RawValue>,
}

pub struct Song {
    pub key: String,
    pub legacy_key: Option<String>,
    pub title: String,
    pub number: String,
    pub author: String,
    pub composer: String,
    pub copyright: String,
    pub ccli: String,
    pub verses: Vec<String>,
    pub order: Option<Vec<usize>>,
    pub source_id: Option<String>,
    pub verse_ids: Vec<String>,
    pub review: Option<ReviewInput>,
    pub music: Option<Music>,
    pub source_index: u32,
}

pub struct ReviewInput {
    pub original: String,
    pub reason: &'static str,
    pub field: String,
    pub detail: String,
}

impl ReviewInput {
    fn location(&self, source_index: u32) -> String {
        format!("Songs[{source_index}].{}", self.field)
    }

    pub(super) fn staged_review(&self, source_index: u32) -> SongReview {
        SongReview {
            state: "order_review".into(),
            reason: self.reason.into(),
            field: self.location(source_index),
        }
    }
}

impl Song {
    pub fn flat(title: &str, verses: Vec<String>) -> Self {
        Self {
            key: format!("title:{}", title.to_lowercase()),
            legacy_key: None,
            title: title.into(),
            number: String::new(),
            author: String::new(),
            composer: String::new(),
            copyright: String::new(),
            ccli: String::new(),
            verses,
            order: None,
            source_id: None,
            verse_ids: Vec::new(),
            review: None,
            music: None,
            source_index: 0,
        }
    }

    #[cfg(test)]
    fn performance(&self) -> impl ExactSizeIterator<Item = &str> {
        assert!(
            self.review.is_none(),
            "review-only songs have no performance"
        );
        let count = self.order.as_ref().map_or(self.verses.len(), Vec::len);
        (0..count).map(|index| {
            let part = self.order.as_ref().map_or(index, |order| order[index]);
            self.verses[part].as_str()
        })
    }
}

pub struct Import {
    pub book: String,
    pub songs: Vec<Song>,
    pub personal: bool,
    pub invalid: u32,
    pub order_rejected: u32,
    pub order_issue: Option<String>,
    pub unmapped: u32,
    pub warnings: Vec<String>,
}

pub fn parse(input: &str) -> Result<Import, String> {
    if input.len() > limits::FILE_BYTES {
        return Err("Songbook is larger than 8 MiB".into());
    }
    let input = input.trim_start_matches('\u{feff}');
    check_depth(input)?;
    let normalized;
    let mut transport = None;
    let raw: &RawValue = match serde_json::from_str(input) {
        Ok(raw) => raw,
        Err(_) => {
            normalized = normalize_export(input)?;
            transport = Some(&normalized);
            serde_json::from_str(&normalized.text).map_err(|error| {
                format!(
                    "Unreadable songbook at line {}, column {}",
                    error.line(),
                    error.column()
                )
            })?
        }
    };
    psalmopen::song::check_source_members(raw).map_err(|error| error.to_string())?;
    let book: Songbook<'_> =
        serde_json::from_str(raw.get()).map_err(|_| "Invalid songbook structure")?;

    let name =
        json_text::decode(book.text, limits::METADATA_BYTES, true).map_err(
            |error| match error {
                TextError::Allocation => "Not enough memory",
                _ => "Invalid songbook name (maximum 64 KiB)",
            },
        )?;
    if name.is_empty() {
        return Err("Invalid songbook name (maximum 64 KiB)".into());
    }
    let mut import = Import {
        book: match name {
            Cow::Borrowed(value) => limits::copy(value)?,
            Cow::Owned(value) => value,
        },
        songs: Vec::new(),
        personal: false,
        invalid: 0,
        order_rejected: 0,
        order_issue: None,
        unmapped: 0,
        warnings: Vec::new(),
    };
    // Reserve room for the bounded batch diagnostics and mapping overhead as well as records.
    let mut staged = 4096
        + import.book.len()
        + transport.map_or(0, |source| {
            source.starts.len() * std::mem::size_of::<(usize, usize)>()
        });
    note_unmapped(
        raw.get(),
        |key| matches!(key, "Text" | "Songs"),
        "$",
        &mut import,
    )?;
    let mut row_number = 0;
    visit_array(book.songs, |row| {
        let original = match transport {
            Some(source) if row.get().starts_with('{') => source
                .original_row(input, row)
                .ok_or("Cannot locate original source record")?,
            _ => row.get(),
        };
        let result = stage_song(row, original, &import.book, &mut staged);
        match result {
            Ok(mut song) => {
                song.source_index = row_number;
                if let Some(review) = &song.review {
                    import.order_rejected += 1;
                    if import.order_issue.is_none() {
                        import.order_issue = Some(format!(
                            "{}: {}",
                            review.location(row_number),
                            review.detail
                        ));
                    }
                }
                let path = format!("Songs[{row_number}]");
                note_unmapped(
                    row.get(),
                    |key| {
                        SOURCE_FIELDS.contains(&key)
                            || song.music.as_ref().is_some_and(|music| match key {
                                "Key" => music.key.is_some(),
                                "Capo" => music.capo.is_some(),
                                _ => false,
                            })
                    },
                    &path,
                    &mut import,
                )?;
                let source: SourceSong<'_> =
                    serde_json::from_str(row.get()).map_err(|_| "Invalid source row")?;
                let mut verse = 0;
                visit_array(source.verses, |item| {
                    let mut tag_mapped = false;
                    if source.sequence.is_some() {
                        let source_verse: Verse<'_> =
                            serde_json::from_str(item.get()).map_err(|_| "Invalid source verse")?;
                        tag_mapped = sequence_marker(source_verse.tag, source_verse.id, verse)
                            == Some(0)
                            && source_verse.text.is_some_and(|text| {
                                json_text::scalars(text).is_ok_and(|mut chars| {
                                    chars.any(|ch| ch.is_ok_and(|ch| !ch.is_whitespace()))
                                })
                            });
                    }
                    let result = note_unmapped(
                        item.get(),
                        |key| matches!(key, "ID" | "Text") || (key == "Tag" && tag_mapped),
                        &format!("{path}.Verses[{verse}]"),
                        &mut import,
                    );
                    verse += 1;
                    result
                })
                .map_err(|_| "Invalid source verses")?;
                import
                    .songs
                    .try_reserve(1)
                    .map_err(|_| "Not enough memory")?;
                import.songs.push(song);
            }
            Err(RowError::Batch(error)) => return Err(error),
            Err(RowError::Invalid) => import.invalid += 1,
            Err(RowError::Order(_)) => import.invalid += 1,
        }
        row_number += 1;
        Ok(())
    })
    .map_err(|error| match error {
        ArrayError::Invalid => "Unreadable song list",
        ArrayError::Item(reason) => reason,
    })?;
    if import.songs.is_empty() && import.order_rejected == 0 {
        return Err("The songbook contains no usable songs".into());
    }
    Ok(import)
}

enum RowError {
    Invalid,
    Order(&'static str),
    Batch(&'static str),
}

fn invalid_text(error: TextError) -> RowError {
    match error {
        TextError::Allocation => RowError::Batch("Not enough memory"),
        _ => RowError::Invalid,
    }
}

fn order_text(error: TextError) -> RowError {
    match error {
        TextError::Allocation => RowError::Batch("Not enough memory"),
        TextError::Limit => RowError::Order("Song metadata exceeds 64 KiB"),
        TextError::Invalid => RowError::Order("Invalid order"),
    }
}

const SOURCE_FIELDS: [&str; 11] = [
    "Text",
    "ID",
    "Guid",
    "Author",
    "Composer",
    "Copyright",
    "CCLI",
    "VerseOrder",
    "VerseSequence",
    "Sequence",
    "Verses",
];

fn stage_song(
    row: &RawValue,
    original: &str,
    book: &str,
    staged: &mut usize,
) -> Result<Song, RowError> {
    // Serde accepts positional arrays for structs, but source songs must be objects.
    if !row.get().starts_with('{') {
        return Err(RowError::Invalid);
    }
    let parsed: SourceSong<'_> = serde_json::from_str(row.get()).map_err(|_| RowError::Invalid)?;
    let title = json_text::decode(parsed.text, limits::TITLE_BYTES, true).map_err(invalid_text)?;
    limits::title(&title).map_err(|_| RowError::Invalid)?;
    let mut metadata = metadata_bytes(book.len(), &title).map_err(|_| RowError::Invalid)?;
    let number = trim_text(read_metadata(parsed.number, &mut metadata, true)?);
    let ccli = trim_text(read_metadata(parsed.ccli, &mut metadata, true)?);
    let guid = read_metadata(parsed.guid, &mut metadata, false)?;
    let author = read_metadata(parsed.author, &mut metadata, false)?;
    let composer = read_metadata(parsed.composer, &mut metadata, false)?;
    let copyright = read_metadata(parsed.copyright, &mut metadata, false)?;
    let mut parts = Vec::new();
    let mut markers = Vec::new();
    let mut source_position = 0;
    let mut blank_parts = false;
    let mut definitions = 0;
    visit_array(parsed.verses, |raw| {
        // Serde also accepts positional arrays for structs; source verses are objects.
        if !raw.get().starts_with('{') {
            return Err(RowError::Invalid);
        }
        let verse: Verse<'_> = serde_json::from_str(raw.get()).map_err(|_| RowError::Invalid)?;
        let id = read_metadata(verse.id, &mut metadata, true)?;
        let marker = if parsed.sequence.is_some() {
            // Charge supplied tag strings/numbers without coercing their raw spelling.
            read_metadata(verse.tag, &mut metadata, true)?;
            sequence_marker(verse.tag, verse.id, source_position)
        } else {
            None
        };
        source_position += 1;
        let text = match verse.text {
            Some(raw) => json_text::decode(raw, limits::TEXT_BYTES - definitions, false)
                .map_err(invalid_text)?,
            None => Cow::Borrowed(""),
        };
        definitions += text.len();
        if !text.trim().is_empty() {
            if parts.len() == limits::SLIDES {
                return Err(RowError::Invalid);
            }
            reserve_one(&mut parts, Reservation::Definition)?;
            parts.push((id, text));
            if parsed.sequence.is_some() {
                reserve_one(&mut markers, Reservation::Marker)?;
                markers.push(marker);
            }
        } else {
            blank_parts = true;
        }
        Ok(())
    })
    .map_err(|error| match error {
        ArrayError::Invalid => RowError::Invalid,
        ArrayError::Item(error) => error,
    })?;
    if parts.is_empty() {
        return Err(RowError::Invalid);
    }

    let has_guid = !guid.trim().is_empty();
    let part_id_bytes = parts.iter().map(|(id, _)| id.len()).sum::<usize>();
    let mut canonical_bytes = book.len()
        + title.len()
        + number.len()
        + ccli.len()
        + usize::from(has_guid) * guid.len()
        + author.len()
        + composer.len()
        + copyright.len()
        + part_id_bytes
        + adapt::videopsalm_definition_metadata(
            parts.len(),
            !author.is_empty(),
            !composer.is_empty(),
        );
    if canonical_bytes > limits::METADATA_BYTES {
        return Err(RowError::Invalid);
    }

    let first = resolve_order(&parts, parsed.verse_order, &mut metadata);
    let second = resolve_order(&parts, parsed.verse_sequence, &mut metadata);
    let sequence = resolve_sequence(
        &parts,
        &markers,
        blank_parts,
        parsed.sequence,
        &title,
        &mut metadata,
    );
    let mut issue = None;
    let mut check = |result, field, raw| match result {
        Ok(order) => Ok(order),
        Err(RowError::Order(reason)) => {
            issue.get_or_insert((String::from(field), raw, reason));
            Ok(None)
        }
        Err(error) => Err(error),
    };
    let first = check(first, "VerseOrder", parsed.verse_order)?;
    let second = check(second, "VerseSequence", parsed.verse_sequence)?;
    let sequence = check(sequence, "Sequence", parsed.sequence)?;
    if let (Some(a), Some(b)) = (&first, &second)
        && a != b
    {
        issue.get_or_insert((
            "VerseSequence".into(),
            parsed.verse_sequence,
            "Conflicting alternative orders",
        ));
    }
    if let Some(sequence) = &sequence {
        for (alternative, field, raw) in [
            (&first, "VerseOrder", parsed.verse_order),
            (&second, "VerseSequence", parsed.verse_sequence),
        ] {
            if alternative.as_ref().is_some_and(|order| order != sequence) {
                issue.get_or_insert((field.into(), raw, "Conflicting alternative orders"));
            }
        }
    }
    if issue.is_none()
        && let Some(field) = unknown_order(row.get()).map_err(|_| RowError::Invalid)?
    {
        issue = Some((field, None, "Unsupported alternative order field"));
    }
    let mut order = None;
    if issue.is_none()
        && let Some((field, raw, indices)) = [
            ("Sequence", parsed.sequence, sequence),
            ("VerseOrder", parsed.verse_order, first),
            ("VerseSequence", parsed.verse_sequence, second),
        ]
        .into_iter()
        .find_map(|(field, raw, indices)| Some((field, raw, indices?)))
    {
        match limits::add(
            canonical_bytes,
            adapt::order_metadata(&indices),
            limits::METADATA_BYTES,
            "Song metadata exceeds 64 KiB",
        ) {
            Ok(total) => {
                canonical_bytes = total;
                order = Some(indices);
            }
            Err(reason) => issue = Some((field.into(), raw, reason)),
        }
    }
    // Optional music cannot make an otherwise admissible performance exceed a budget.
    let music = if issue.is_none() {
        read_music(parsed.key, parsed.capo, metadata, canonical_bytes)?
    } else {
        None
    };
    let key = if has_guid {
        format!("guid:{}", guid.trim())
    } else if !number.is_empty() {
        format!("number:{number}")
    } else {
        format!("title:{}", title.to_lowercase())
    };
    // The v1 adapter used Number's display spelling for numeric song IDs.
    // Never use it to resolve verse references or as the new source identity.
    let legacy_key = if !has_guid && key.starts_with("number:") {
        parsed
            .number
            .filter(|raw| matches!(raw.get().as_bytes().first(), Some(b'-' | b'0'..=b'9')))
            .and_then(|raw| serde_json::from_str::<serde_json::Number>(raw.get()).ok())
            .map(|number| format!("number:{number}"))
            .filter(|legacy| *legacy != key)
    } else {
        None
    };
    let issue = issue.map(|(field, raw, reason)| {
        let detail = order_count(raw).map_or_else(
            || reason.to_owned(),
            |count| format!("{reason} ({count} references)"),
        );
        let reason = match reason {
            "Order exceeds 512 references"
            | "Expanded lyrics exceed 128 KiB"
            | "Performance exceeds 5000 slides"
            | "Materialized song exceeds 8 MiB"
            | "Song metadata exceeds 64 KiB" => "orderLimit",
            "Unknown or ambiguous verse reference" => "orderUnresolved",
            "Unknown or ambiguous VideoPsalm marker" => "orderMarker",
            "Blank part affects Sequence" => "orderBlank",
            "Empty explicit order" | "Invalid order" => "orderInvalid",
            "Unsupported Sequence token" => "orderToken",
            "Conflicting alternative orders" => "orderConflict",
            _ => "orderUnsupported",
        };
        (field, reason, detail)
    });
    let new_staged = [
        definitions,
        parts.len() * 2 * std::mem::size_of::<String>(),
        part_id_bytes,
        markers.len() * std::mem::size_of::<Option<u8>>(),
        order
            .as_ref()
            .map_or(0, |order| order.len() * std::mem::size_of::<usize>()),
        key.len(),
        legacy_key.as_ref().map_or(0, String::len),
        title.len(),
        number.len(),
        ccli.len(),
        author.len(),
        composer.len(),
        copyright.len(),
        guid.len(),
        music
            .as_ref()
            .and_then(|music| music.key.as_ref())
            .map_or(0, String::len),
        issue.as_ref().map_or(0, |(field, _, detail)| {
            original.len() + field.len() + detail.len()
        }),
        std::mem::size_of::<Song>(),
    ]
    .into_iter()
    .try_fold(*staged, |total, bytes| {
        limits::add(
            total,
            bytes,
            limits::STAGING_BYTES,
            "Import staging exceeds 32 MiB",
        )
    })
    .map_err(RowError::Batch)?;
    let mut verses = Vec::new();
    let mut verse_ids = Vec::new();
    verses
        .try_reserve_exact(parts.len())
        .map_err(|_| RowError::Batch("Not enough memory"))?;
    verse_ids
        .try_reserve_exact(parts.len())
        .map_err(|_| RowError::Batch("Not enough memory"))?;
    #[cfg(test)]
    STAGED_DEFINITIONS.with(|count| count.set(count.get() + parts.len()));
    for (id, text) in parts {
        verses.push(stage_text(text)?);
        verse_ids.push(stage_text(id)?);
    }
    let review = issue
        .map(|(field, reason, detail)| -> Result<_, RowError> {
            Ok(ReviewInput {
                original: limits::copy(original).map_err(RowError::Batch)?,
                reason,
                field,
                detail,
            })
        })
        .transpose()?;
    *staged = new_staged;
    Ok(Song {
        key,
        legacy_key,
        title: stage_text(title)?,
        number: stage_text(number)?,
        author: stage_text(author)?,
        composer: stage_text(composer)?,
        copyright: stage_text(copyright)?,
        ccli: stage_text(ccli)?,
        verses,
        order,
        source_id: if has_guid {
            Some(stage_text(guid)?)
        } else {
            None
        },
        verse_ids,
        review,
        music,
        source_index: 0,
    })
}

fn read_music(
    key: Option<&RawValue>,
    capo: Option<&RawValue>,
    source_bytes: usize,
    canonical_bytes: usize,
) -> Result<Option<Music>, RowError> {
    let source_remaining = limits::METADATA_BYTES - source_bytes;
    let key_budget = source_remaining
        .min(limits::METADATA_BYTES.saturating_sub(canonical_bytes))
        .min(32 * char::MAX.len_utf8());
    let key = if let Some(raw) = key {
        match json_text::decode(raw, key_budget, false) {
            Ok(value) if !value.trim().is_empty() && value.chars().count() <= 32 => {
                Some(stage_text(value)?)
            }
            Err(TextError::Allocation) => return Err(RowError::Batch("Not enough memory")),
            _ => None,
        }
    } else {
        None
    };
    let capo_budget = source_remaining - key.as_ref().map_or(0, String::len);
    let capo = capo
        .map(RawValue::get)
        // The entire supported range is at most two bytes; do not scan longer tokens.
        .filter(|token| token.len() <= capo_budget.min(2) && json_text::plain_integer(token))
        .and_then(|token| token.parse::<i8>().ok())
        .filter(|value| (-1..=24).contains(value));
    Ok((key.is_some() || capo.is_some()).then_some(Music { key, capo }))
}

fn stage_text(value: Cow<'_, str>) -> Result<String, RowError> {
    match value {
        Cow::Borrowed(value) => limits::copy(value).map_err(RowError::Batch),
        Cow::Owned(value) => Ok(value),
    }
}

#[cfg(test)]
thread_local! {
    static STAGED_DEFINITIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn metadata_bytes(total: usize, value: &str) -> Result<usize, &'static str> {
    limits::add(
        total,
        value.len(),
        limits::METADATA_BYTES,
        "Song metadata exceeds 64 KiB",
    )
}

fn read_metadata<'a>(
    raw: Option<&'a RawValue>,
    metadata: &mut usize,
    is_identifier: bool,
) -> Result<Cow<'a, str>, RowError> {
    let Some(raw) = raw else {
        return Ok(Cow::Borrowed(""));
    };
    let remaining = limits::METADATA_BYTES - *metadata;
    let value = if is_identifier {
        identifier(raw, remaining)
    } else {
        json_text::decode(raw, remaining, false)
    }
    .map_err(invalid_text)?;
    *metadata = metadata_bytes(*metadata, &value).map_err(|_| RowError::Invalid)?;
    Ok(value)
}

pub(super) enum ArrayError<E> {
    Invalid,
    Item(E),
}

// Visit one borrowed input record at a time; don't build a JSON value tree for a songbook.
pub(super) fn visit_array<'a, E>(
    raw: &'a RawValue,
    mut item: impl FnMut(&'a RawValue) -> Result<(), E>,
) -> Result<(), ArrayError<E>> {
    if !raw.get().starts_with('[') {
        return Err(ArrayError::Invalid);
    }
    struct Array<F>(F);
    impl<'a, F: FnMut(&'a RawValue) -> Result<(), &'static str>> Visitor<'a> for Array<F> {
        type Value = ();

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an array")
        }

        fn visit_seq<A: SeqAccess<'a>>(mut self, mut array: A) -> Result<(), A::Error> {
            while let Some(value) = array.next_element::<&RawValue>()? {
                (self.0)(value).map_err(A::Error::custom)?;
            }
            Ok(())
        }
    }
    let mut failure = None;
    let mut visit = |raw: &'a RawValue| {
        item(raw).map_err(|error| {
            failure = Some(error);
            "Array item rejected"
        })
    };
    let result = serde_json::Deserializer::from_str(raw.get()).deserialize_seq(Array(&mut visit));
    match failure {
        Some(error) => Err(ArrayError::Item(error)),
        None => result.map_err(|_| ArrayError::Invalid),
    }
}

fn check_depth(input: &str) -> Result<(), &'static str> {
    let mut depth = 0;
    let mut quoted = false;
    let mut bytes = input.bytes();
    while let Some(byte) = bytes.next() {
        match byte {
            b'\\' if quoted => {
                bytes.next();
            }
            b'"' => quoted = !quoted,
            b'{' | b'[' if !quoted => {
                depth = limits::add(depth, 1, 32, "Songbook nesting exceeds 32")?
            }
            b'}' | b']' if !quoted => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    Ok(())
}

fn object_keys(raw: &str, mut key: impl FnMut(&str)) -> Result<(), &'static str> {
    struct Keys<F>(F);
    impl<'de, F: FnMut(&str)> Visitor<'de> for Keys<F> {
        type Value = ();

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a source object")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(mut self, mut map: A) -> Result<(), A::Error> {
            while let Some(key) = map.next_key::<String>()? {
                (self.0)(&key);
                map.next_value::<serde::de::IgnoredAny>()?;
            }
            Ok(())
        }
    }
    serde_json::Deserializer::from_str(raw)
        .deserialize_map(Keys(&mut key))
        .map_err(|_| "Invalid source object")
}

fn note_unmapped(
    raw: &str,
    mut is_mapped: impl FnMut(&str) -> bool,
    path: &str,
    import: &mut Import,
) -> Result<(), &'static str> {
    object_keys(raw, |key| {
        if !is_mapped(key) {
            import.unmapped += 1;
            if import.warnings.len() < 12 {
                let display = if key.len() <= 64
                    && key
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
                {
                    key
                } else {
                    "<member>"
                };
                import.warnings.push(format!("{path}.{display}"));
            }
        }
    })
}

fn unknown_order(raw: &str) -> Result<Option<String>, &'static str> {
    const ORDER_FIELDS: &[&str] = &[
        "VerseOrder",
        "VerseSequence",
        "VerseOrders",
        "VerseSequences",
        "Sequence",
        "Sequences",
        "Order",
        "Orders",
        "Arrangement",
        "Arrangements",
        "AlternateOrders",
        "AlternativeOrders",
        "AlternateVerseOrders",
        "AlternativeVerseOrders",
        "AlternateArrangements",
        "AlternativeArrangements",
    ];
    let mut found = None;
    object_keys(raw, |key| {
        if found.is_none()
            && !SOURCE_FIELDS.contains(&key)
            && ORDER_FIELDS
                .iter()
                .any(|field| field.eq_ignore_ascii_case(key))
        {
            found = Some(key.into());
        }
    })?;
    Ok(found)
}

fn order_count(raw: Option<&RawValue>) -> Option<usize> {
    let raw = raw?;
    if raw.get().starts_with('"') {
        let mut count = 0;
        let mut inside = false;
        for ch in json_text::scalars(raw).ok()? {
            let ch = ch.ok()?;
            let token = !ch.is_whitespace() && !matches!(ch, ',' | ';');
            count += usize::from(token && !inside);
            inside = token;
        }
        Some(count)
    } else {
        let mut count = 0;
        visit_array(raw, |_| {
            count += 1;
            Ok::<_, ()>(())
        })
        .ok()?;
        Some(count)
    }
}

// Derived markers never replace opaque source IDs. Only these exact raw tokens
// have local evidence; null, quoted numbers, fractions and exponents do not.
fn sequence_marker(tag: Option<&RawValue>, id: Option<&RawValue>, position: usize) -> Option<u8> {
    match (tag.map(RawValue::get), id.map(RawValue::get)) {
        (None, None) if position == 0 => Some(1),
        (None, Some(id)) if id.len() == 1 && matches!(id.as_bytes()[0], b'1'..=b'9') => {
            Some(id.as_bytes()[0] - b'0')
        }
        (Some("1"), Some("0")) => Some(0),
        _ => None,
    }
}

// Old review rows already contain the exact source fragment. Diagnose only
// verified missing markers; repeated or unfamiliar definitions stay ambiguous.
pub(super) fn missing_marker(fragment: &str) -> Option<u8> {
    let normalized = normalize_export(fragment).ok()?;
    let song: SourceSong<'_> = serde_json::from_str(&normalized.text).ok()?;
    let mut present = [false; 10];
    let mut position = 0;
    visit_array(song.verses, |raw| {
        let verse: Verse<'_> = serde_json::from_str(raw.get()).map_err(|_| ())?;
        let marker = sequence_marker(verse.tag, verse.id, position).ok_or(())?;
        present[marker as usize] = true;
        position += 1;
        Ok::<_, ()>(())
    })
    .ok()?;
    let sequence = json_text::decode(song.sequence?, limits::METADATA_BYTES, false).ok()?;
    for token in sequence.split_ascii_whitespace() {
        let marker = match token.as_bytes() {
            b"C" => 0,
            [b'V', digit @ b'1'..=b'9'] => digit - b'0',
            _ => return None,
        };
        if !present[marker as usize] {
            return Some(marker);
        }
    }
    None
}

fn resolve_sequence(
    parts: &[(Cow<'_, str>, Cow<'_, str>)],
    markers: &[Option<u8>],
    blank_parts: bool,
    raw: Option<&RawValue>,
    title: &str,
    metadata: &mut usize,
) -> Result<Option<Vec<usize>>, RowError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    if !raw.get().starts_with('"') {
        return Err(RowError::Order("Invalid order"));
    }
    let mut tokens = Vec::new();
    let mut token = [0_u8; 2];
    let mut length = 0;
    let finish = |tokens: &mut Vec<u8>, token: [u8; 2], length| {
        if length == 0 {
            return Ok(());
        }
        let marker = match (token, length) {
            ([b'C', _], 1) => 0,
            ([b'V', digit @ b'1'..=b'9'], 2) => digit - b'0',
            _ => return Err(RowError::Order("Unsupported Sequence token")),
        };
        limits::add(
            tokens.len(),
            1,
            limits::ORDER_REFS,
            "Order exceeds 512 references",
        )
        .map_err(RowError::Order)?;
        reserve_one(tokens, Reservation::Sequence)?;
        tokens.push(marker);
        Ok(())
    };
    for ch in json_text::scalars(raw).map_err(order_text)? {
        let ch = ch.map_err(order_text)?;
        if ch.is_ascii_whitespace() {
            finish(&mut tokens, token, length)?;
            length = 0;
        } else {
            *metadata = limits::add(
                *metadata,
                ch.len_utf8(),
                limits::METADATA_BYTES,
                "Song metadata exceeds 64 KiB",
            )
            .map_err(RowError::Order)?;
            if !ch.is_ascii() || length == token.len() {
                return Err(RowError::Order("Unsupported Sequence token"));
            }
            token[length] = ch as u8;
            length += 1;
        }
    }
    finish(&mut tokens, token, length)?;
    if tokens.is_empty() {
        return Err(RowError::Order("Empty explicit order"));
    }
    if blank_parts {
        return Err(RowError::Order("Blank part affects Sequence"));
    }
    for marker in markers {
        let marker = marker.ok_or(RowError::Order("Unknown or ambiguous VideoPsalm marker"))?;
        *metadata = limits::add(
            *metadata,
            if marker == 0 { 1 } else { 2 },
            limits::METADATA_BYTES,
            "Song metadata exceeds 64 KiB",
        )
        .map_err(RowError::Order)?;
    }
    let positional = tokens.len() == markers.len()
        && tokens
            .iter()
            .zip(markers)
            .all(|(token, marker)| Some(*token) == *marker);
    let mut ordered = Vec::new();
    let (mut expanded, mut materialized, mut slides) = (0, 0, 0);
    for (position, token) in tokens.into_iter().enumerate() {
        let index = if positional {
            position
        } else {
            let mut candidates = markers
                .iter()
                .enumerate()
                .filter(|(_, marker)| **marker == Some(token));
            match (candidates.next(), candidates.next()) {
                (Some((index, _)), None) => index,
                _ => return Err(RowError::Order("Unknown or ambiguous verse reference")),
            }
        };
        slides = limits::add(slides, 1, limits::SLIDES, "Performance exceeds 5000 slides")
            .map_err(RowError::Order)?;
        expanded = limits::add(
            expanded,
            parts[index].1.len(),
            limits::TEXT_BYTES,
            "Expanded lyrics exceed 128 KiB",
        )
        .map_err(RowError::Order)?;
        // Same per-slide payload accounting as the canonical planner, before any text clones.
        materialized = limits::add(
            materialized,
            parts[index].1.len() + 2 * title.len() + " · ".len() + slides.ilog10() as usize + 1,
            limits::SONG_BYTES,
            "Materialized song exceeds 8 MiB",
        )
        .map_err(RowError::Order)?;
        reserve_one(&mut ordered, Reservation::Order)?;
        ordered.push(index);
    }
    Ok(Some(ordered))
}

fn resolve_order(
    parts: &[(Cow<'_, str>, Cow<'_, str>)],
    order: Option<&RawValue>,
    metadata: &mut usize,
) -> Result<Option<Vec<usize>>, RowError> {
    let Some(order) = order else {
        return Ok(None);
    };
    let mut by_id = Vec::new();
    by_id
        .try_reserve_exact(parts.len())
        .map_err(|_| RowError::Batch("Not enough memory"))?;
    by_id.extend(
        parts
            .iter()
            .enumerate()
            .filter(|(_, (id, _))| !id.trim().is_empty())
            .map(|(index, (id, _))| (id.trim(), index)),
    );
    by_id.sort_unstable_by_key(|&(id, _)| id);
    let mut ordered = Vec::new();
    let mut expanded = 0;
    let mut add = |id: &str, metadata: &mut usize| -> Result<(), RowError> {
        limits::add(
            ordered.len(),
            1,
            limits::ORDER_REFS,
            "Order exceeds 512 references",
        )
        .map_err(RowError::Order)?;
        *metadata = metadata_bytes(*metadata, id).map_err(RowError::Order)?;
        let id = id.trim();
        let start = by_id.partition_point(|&(key, _)| key < id);
        let mut matches = by_id[start..].iter().take_while(|&&(key, _)| key == id);
        let index = match (matches.next(), matches.next()) {
            (Some(&(_, index)), None) => index,
            _ => return Err(RowError::Order("Unknown or ambiguous verse reference")),
        };
        expanded = limits::add(
            expanded,
            parts[index].1.len(),
            limits::TEXT_BYTES,
            "Expanded lyrics exceed 128 KiB",
        )
        .map_err(RowError::Order)?;
        reserve_one(&mut ordered, Reservation::Order)?;
        ordered.push(index);
        Ok(())
    };
    if order.get().starts_with('"') {
        let mut token = String::new();
        for ch in json_text::scalars(order).map_err(order_text)? {
            let ch = ch.map_err(order_text)?;
            if ch.is_whitespace() || matches!(ch, ',' | ';') {
                if !token.is_empty() {
                    add(&token, metadata)?;
                    token.clear();
                }
            } else {
                limits::add(
                    token.len(),
                    ch.len_utf8(),
                    limits::METADATA_BYTES - *metadata,
                    "Song metadata exceeds 64 KiB",
                )
                .map_err(RowError::Order)?;
                token
                    .try_reserve(ch.len_utf8())
                    .map_err(|_| RowError::Batch("Not enough memory"))?;
                token.push(ch);
            }
        }
        if !token.is_empty() {
            add(&token, metadata)?;
        }
    } else {
        visit_array(order, |value| {
            let id = identifier(value, limits::METADATA_BYTES - *metadata).map_err(order_text)?;
            add(&id, metadata)
        })
        .map_err(|error| match error {
            ArrayError::Invalid => RowError::Order("Invalid order"),
            ArrayError::Item(error) => error,
        })?;
    }
    if ordered.is_empty() {
        return Err(RowError::Order("Empty explicit order"));
    }
    Ok(Some(ordered))
}

fn identifier(raw: &RawValue, budget: usize) -> Result<Cow<'_, str>, TextError> {
    let value = raw.get();
    match value.as_bytes().first() {
        Some(b'"') => json_text::decode(raw, budget, false),
        Some(b'-' | b'0'..=b'9') if value.len() > budget => Err(TextError::Limit),
        // A source identifier is opaque, including numeric tokens outside integer or float range.
        Some(b'-' | b'0'..=b'9') => Ok(Cow::Borrowed(value)),
        _ => Ok(Cow::Borrowed("")),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reservation {
    Definition,
    Marker,
    Sequence,
    Order,
}

fn reserve_one<T>(values: &mut Vec<T>, _site: Reservation) -> Result<(), RowError> {
    #[cfg(test)]
    FAIL_RESERVATION.with(|failure| {
        if let Some((site, remaining)) = failure.get()
            && site == _site
        {
            failure.set(remaining.checked_sub(1).map(|count| (site, count)));
            if remaining == 0 {
                return Err(RowError::Batch("Not enough memory"));
            }
        }
        Ok(())
    })?;
    values
        .try_reserve(1)
        .map_err(|_| RowError::Batch("Not enough memory"))
}

#[cfg(test)]
thread_local! {
    static FAIL_RESERVATION: std::cell::Cell<Option<(Reservation, usize)>> = const { std::cell::Cell::new(None) };
}

fn trim_text(value: Cow<'_, str>) -> Cow<'_, str> {
    match value {
        Cow::Borrowed(value) => Cow::Borrowed(value.trim()),
        Cow::Owned(mut value) => {
            let start = value.len() - value.trim_start().len();
            let end = value.trim_end().len().max(start);
            value.truncate(end);
            value.drain(..start);
            Cow::Owned(value)
        }
    }
}

struct Normalized {
    text: String,
    starts: Vec<(usize, usize)>,
}

impl Normalized {
    fn original_row<'a>(&self, input: &'a str, row: &RawValue) -> Option<&'a str> {
        let offset = row
            .get()
            .as_ptr()
            .addr()
            .checked_sub(self.text.as_ptr().addr())?;
        let source = |offset| {
            self.starts
                .binary_search_by_key(&offset, |&(normalized, _)| normalized)
                .ok()
                .map(|index| self.starts[index].1)
        };
        input.get(source(offset)?..source(offset + row.get().len())?)
    }
}

fn normalize_export(input: &str) -> Result<Normalized, &'static str> {
    let mut output = String::new();
    let mut starts = Vec::new();
    let mut depth = 0_usize;
    let mut chars = input.char_indices().peekable();
    let mut quoted = false;
    while let Some((start, c)) = chars.next() {
        if !quoted {
            // Record the boundaries of objects directly in top-level arrays.
            let boundary = match (c, depth) {
                ('{', 2) => Some((output.len(), start)),
                ('}', 3) => Some((output.len() + 1, start + 1)),
                _ => None,
            };
            if let Some(boundary) = boundary {
                if starts.len() >= limits::STAGING_BYTES / std::mem::size_of::<(usize, usize)>() {
                    return Err("Import staging exceeds 32 MiB");
                }
                starts.try_reserve(1).map_err(|_| "Not enough memory")?;
                starts.push(boundary);
            }
            match c {
                '{' | '[' => depth += 1,
                '}' | ']' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        let mut write = |text: &str| -> Result<(), &'static str> {
            limits::add(
                output.len(),
                text.len(),
                limits::FILE_BYTES,
                "Normalized songbook exceeds 8 MiB",
            )?;
            output
                .try_reserve(text.len())
                .map_err(|_| "Not enough memory")?;
            output.push_str(text);
            Ok(())
        };
        let original = &input[start..start + c.len_utf8()];
        if quoted {
            match c {
                '\\' => {
                    write(original)?;
                    if let Some((at, escaped)) = chars.next() {
                        write(&input[at..at + escaped.len_utf8()])?;
                    }
                }
                '"' => {
                    write(original)?;
                    quoted = false;
                }
                '\r' if chars.peek().is_some_and(|(_, next)| *next == '\n') => {}
                '\n' | '\r' => write("\\n")?,
                '\t' => write("\\t")?,
                _ => write(original)?,
            }
        } else if c == '"' {
            quoted = true;
            write(original)?;
        } else if c.is_ascii_alphabetic() || c == '_' {
            while chars
                .peek()
                .is_some_and(|(_, c)| c.is_ascii_alphanumeric() || matches!(c, '_' | ' '))
            {
                chars.next();
            }
            let end = chars.peek().map_or(input.len(), |(offset, _)| *offset);
            let word = &input[start..end];
            if chars.peek().is_some_and(|(_, next)| *next == ':') {
                write("\"")?;
                write(word.trim_end())?;
                write("\"")?;
            } else {
                write(word)?;
            }
        } else {
            write(original)?;
        }
    }
    Ok(Normalized {
        text: output,
        starts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn numeric_source_references_are_compared_without_rounding() {
        let source = r#"{"Text":"Book","Songs":[{
            "Text":"Title","VerseOrder":[18446744073709551617],
            "Verses":[{"ID":18446744073709551616,"Text":"Wrong verse"}]
        }]}"#;
        let batch = parse(source).unwrap();
        assert_eq!(batch.songs[0].verse_ids, ["18446744073709551616"]);
        assert_eq!(
            batch.songs[0].review.as_ref().unwrap().reason,
            "orderUnresolved"
        );
        let exact = source.replace("18446744073709551617", "18446744073709551616");
        assert_eq!(
            parse(&exact).unwrap().songs[0]
                .performance()
                .collect::<Vec<_>>(),
            ["Wrong verse"]
        );
    }

    #[test]
    fn duplicate_decoded_keys_abort_the_whole_songbook_before_staging() {
        for source in [
            r#"{Text:"Book",Songs:[{Text:"Valid",Verses:[{Text:"A"}]},{Text:"Duplicate",Text:"Duplicate",Verses:[{Text:"B"}]}]}"#,
            r#"{"Text":"Book","Songs":[{"Text":"Valid","Verses":[{"Text":"A"}]},{"Text":"Duplicate","Verses":[{"Text":"B"}],"X":1,"\u0058":2}]}"#,
            r#"{"Text":"Book","Songs":[{"Text":"Valid","Verses":[{"Text":"A"}],"Extra":{"children":[{"ID":"1","\u0049D":"2"}]}}]}"#,
        ] {
            let before = STAGED_DEFINITIONS.with(|count| count.get());
            assert!(
                parse(source)
                    .err()
                    .unwrap()
                    .contains("Duplicate object member")
            );
            assert_eq!(STAGED_DEFINITIONS.with(|count| count.get()), before);
        }
    }

    #[test]
    fn unrelated_metadata_warns_without_holding_a_playable_song() {
        let source = r#"{"Text":"Book","Songs":[{"Text":"Title","BorderColor":"blue",
            "VerseOrder":["C"],"Verses":[{"ID":"C","Text":"Chorus"}]}]}"#;
        let batch = parse(source).unwrap();
        assert_eq!(batch.warnings, ["Songs[0].BorderColor"]);
        assert!(batch.songs[0].review.is_none());
        assert_eq!(batch.songs[0].performance().collect::<Vec<_>>(), ["Chorus"]);
    }

    fn repeated_song(bytes: usize, count: usize) -> Value {
        serde_json::json!({
            "Text": "Repeated", "VerseOrder": vec!["C"; count],
            "Verses": [{"ID": "C", "Text": "x".repeat(bytes)}]
        })
    }

    fn book(songs: Vec<Value>) -> String {
        serde_json::json!({"Text": "Fixture", "Songs": songs}).to_string()
    }

    #[test]
    fn reservation_failure_in_the_second_song_aborts_the_whole_import() {
        let mut first = repeated_song(1, 1);
        first["Text"] = "First".into();
        let source = book(vec![first, repeated_song(1, 1)]);
        for site in [Reservation::Definition, Reservation::Order] {
            let mut db = rusqlite::Connection::open_in_memory().unwrap();
            super::super::initialize(&db).unwrap();
            let before = STAGED_DEFINITIONS.with(|count| count.get());
            FAIL_RESERVATION.with(|failure| failure.set(Some((site, 1))));
            assert_eq!(
                super::super::import_source(&mut db, &source)
                    .err()
                    .as_deref(),
                Some("Not enough memory")
            );
            assert_eq!(STAGED_DEFINITIONS.with(|count| count.get()) - before, 1);
            for table in ["songs", "song_search"] {
                let count: u32 = db
                    .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                        row.get(0)
                    })
                    .unwrap();
                assert_eq!(count, 0);
            }
        }
    }

    #[test]
    fn rejects_large_escaped_titles() {
        let mut oversized = repeated_song(1, 1);
        oversized["Text"] = format!("{}\n", "x".repeat(2 * 1024 * 1024)).into();
        let batch = parse(&book(vec![oversized, repeated_song(1, 1)])).unwrap();
        assert_eq!(batch.invalid, 1);
        assert_eq!(batch.songs.len(), 1);
    }

    #[test]
    fn imports_exact_expansion_and_rejects_oversized_explicit_orders() {
        let mut exact = repeated_song(256, 512);
        exact["Text"] = "Exact".into();
        let data = parse(&book(vec![
            exact,
            repeated_song(257, 512),
            repeated_song(1, 513),
        ]))
        .unwrap();
        assert_eq!(
            data.songs
                .iter()
                .filter(|song| song.review.is_none())
                .count(),
            1
        );
        assert_eq!(data.songs[0].verses.len(), 1);
        assert_eq!(data.songs[0].performance().len(), 512);
        assert_eq!(
            data.songs[0].performance().map(str::len).sum::<usize>(),
            128 * 1024
        );
        assert_eq!(data.order_rejected, 2);
        let copies = STAGED_DEFINITIONS.with(|count| count.get());
        let rejected = parse(&book(vec![repeated_song(257, 512)])).unwrap();
        assert!(rejected.songs[0].review.is_some());
        assert_eq!(rejected.songs[0].verses.len(), 1);
        assert!(rejected.songs[0].order.is_none());
        let error = rejected.order_issue.unwrap();
        assert_eq!(STAGED_DEFINITIONS.with(|count| count.get()), copies + 1);
        assert!(
            error.contains("VerseOrder") && error.contains("128 KiB"),
            "{error}"
        );
    }

    #[test]
    fn imported_titles_are_trimmed_and_bounded_before_expansion() {
        let mut exact = repeated_song(1, 512);
        exact["Text"] = format!(" {} ", "🎵".repeat(160)).into();
        let mut over = exact.clone();
        over["Text"] = "🎵".repeat(161).into();
        let mut blank = exact.clone();
        blank["Text"] = " \t".into();
        let data = parse(&book(vec![over, blank, exact])).unwrap();
        assert_eq!(data.invalid, 2);
        assert_eq!(data.songs[0].title, "🎵".repeat(160));
    }

    #[test]
    fn checks_input_size_depth_and_unused_definitions() {
        let mut input = book(vec![repeated_song(1, 1)]);
        input.extend(std::iter::repeat_n(' ', limits::FILE_BYTES - input.len()));
        assert!(parse(&input).is_ok());
        input.push(' ');
        assert!(parse(&input).is_err());
        assert!(check_depth(&format!("{}0{}", "[".repeat(32), "]".repeat(32))).is_ok());
        assert!(check_depth(&format!("{}0{}", "[".repeat(33), "]".repeat(33))).is_err());

        let mut exact = repeated_song(1, 1);
        exact["Verses"][0]["Text"] = "x".into();
        exact["Verses"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"ID": "unused", "Text": "x".repeat(limits::TEXT_BYTES - 1)}));
        let mut over = exact.clone();
        over["Verses"][1]["Text"] = "x".repeat(limits::TEXT_BYTES).into();
        let data = parse(&book(vec![exact, over])).unwrap();
        assert_eq!(data.invalid, 1);
        assert_eq!(data.songs[0].performance().collect::<Vec<_>>(), ["x"]);
    }

    #[test]
    fn counts_decoded_metadata_and_each_reference_at_the_limit() {
        let mut exact = repeated_song(1, 512);
        let author = "ł".repeat(256);
        let used = "Fixture".len() + "Repeated".len() + 1 + 512 + author.len();
        let padding = " ".repeat(limits::METADATA_BYTES - used);
        // Literal references charge their decoded padding only to the source budget.
        exact["Author"] = author.into();
        exact["VerseOrder"][0] = format!("C{padding}").into();
        let mut over = exact.clone();
        over["VerseOrder"][0] = format!("C{padding} ").into();
        let data = parse(&book(vec![exact, over])).unwrap();
        assert_eq!(
            data.songs
                .iter()
                .filter(|song| song.review.is_none())
                .count(),
            1
        );
        assert_eq!(data.order_rejected, 1);
        assert!(data.order_issue.unwrap().contains("64 KiB"));
    }

    #[test]
    fn staging_preflights_the_last_song_before_expansion() {
        let raw = repeated_song(256, 512).to_string();
        let row: &RawValue = serde_json::from_str(&raw).unwrap();
        let mut cost = 0;
        assert!(stage_song(row, row.get(), "Fixture", &mut cost).is_ok());
        let mut exact = limits::STAGING_BYTES - cost;
        let mut over = exact + 1;
        assert!(stage_song(row, row.get(), "Fixture", &mut exact).is_ok());
        assert_eq!(exact, limits::STAGING_BYTES);
        let copies = STAGED_DEFINITIONS.with(|count| count.get());
        assert!(matches!(
            stage_song(row, row.get(), "Fixture", &mut over),
            Err(RowError::Batch(_))
        ));
        assert_eq!(STAGED_DEFINITIONS.with(|count| count.get()), copies);
    }

    #[test]
    fn reads_legacy_newlines_and_escaped_quotes_and_preserves_a_repeated_part() {
        let input = "\u{feff}{ Text:\"Próba\", Songs:[{Text:\"Mój \\\"test\\\"\", ID:21, \
            VerseOrder:\"V C C\", Verses:[{ID:\"V\",Text:\"Pierwsza linia\r\nDruga linia\"},\
            {ID:\"C\",Text:\"Powtórka\"}]}, {Text:\"Brak części\", Verses:[]}]}";
        let data = parse(input).unwrap();
        assert_eq!(data.book, "Próba");
        assert_eq!(data.invalid, 1);
        assert_eq!(data.order_rejected, 0);
        assert_eq!(data.songs[0].number, "21");
        assert_eq!(data.songs[0].title, "Mój \"test\"");
        assert_eq!(
            data.songs[0].performance().collect::<Vec<_>>(),
            ["Pierwsza linia\nDruga linia", "Powtórka", "Powtórka"]
        );
    }

    #[test]
    fn refuses_unrecognized_order_without_substituting_source_order() {
        let result = parse(
            r#"{"Text":"Próba","Songs":[{"Text":"Tytuł","VerseOrder":"unknown","Verses":[{"Text":"A"},{"Text":"B"}]}]}"#,
        );
        let result = result.unwrap();
        assert!(result.songs[0].review.is_some());
        assert!(result.songs[0].order.is_none());
        assert!(
            result
                .order_issue
                .unwrap()
                .contains("Unknown or ambiguous verse reference")
        );
        assert!(parse("{broken").is_err());
        assert!(parse(&" ".repeat(limits::FILE_BYTES + 1)).is_err());
    }
}
