use super::import;
use psalmopen::song::{
    Arrangement, Credit, CreditRole, Diagnostic, Draft, ErrorKind, ModelVersion, Origin,
    OriginFormat, Section, SectionKind, Song,
};

const SECTION_PREFIX: &str = "s";
const PERFORMANCE_ID: &str = "performance";

// Draft-1 charges generated string values as well as the imported metadata.
pub(super) fn videopsalm_definition_metadata(
    sections: usize,
    author: bool,
    composer: bool,
) -> usize {
    "draft-1".len()
        + "videopsalm".len()
        + usize::from(author) * "unspecified".len()
        + usize::from(composer) * "music".len()
        + sections * "lyrics".len()
        + (0..sections).map(section_id_bytes).sum::<usize>()
}

pub(super) fn order_metadata(order: &[usize]) -> usize {
    PERFORMANCE_ID.len() + order.iter().copied().map(section_id_bytes).sum::<usize>()
}

fn section_id_bytes(index: usize) -> usize {
    SECTION_PREFIX.len() + (index + 1).ilog10() as usize + 1
}

fn optional(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

pub(super) fn canonical(
    book: &str,
    row: &import::Song,
    format: OriginFormat,
) -> Result<Song, Diagnostic> {
    if row.review.is_some() {
        return Err(Diagnostic {
            kind: ErrorKind::Selection,
            path: "$.arrangements".into(),
            reason: "A review-only record has no playable arrangement",
        });
    }
    let sections = row
        .verses
        .iter()
        .enumerate()
        .map(|(index, text)| Section {
            id: format!("{SECTION_PREFIX}{}", index + 1),
            kind: SectionKind::Lyrics,
            role: None,
            source_id: row
                .verse_ids
                .get(index)
                .filter(|id| !id.is_empty())
                .cloned(),
            language: None,
            translit: None,
            slides: Some(vec![text.clone()]),
        })
        .collect();
    let arrangements = row
        .order
        .as_ref()
        .map(|indices| Arrangement {
            id: PERFORMANCE_ID.into(),
            name: None,
            order: indices
                .iter()
                .map(|index| format!("{SECTION_PREFIX}{}", index + 1))
                .collect(),
        })
        .into_iter()
        .collect();
    let credits: Vec<_> = [
        (&row.author, CreditRole::Unspecified),
        (&row.composer, CreditRole::Music),
    ]
    .into_iter()
    .filter(|(name, _)| !name.is_empty())
    .map(|(name, role)| Credit {
        name: name.clone(),
        role,
        language: None,
    })
    .collect();
    let payload = Draft {
        model_version: ModelVersion::Draft1,
        title: row.title.trim().to_owned(),
        alternate_titles: None,
        origin: Origin {
            format,
            book_id: None,
            book_title: optional(book),
            song_id: row.source_id.clone(),
            number: optional(&row.number),
        },
        credits: (!credits.is_empty()).then_some(credits),
        copyright: optional(&row.copyright),
        ccli: optional(&row.ccli),
        music: row.music.clone(),
        sections,
        arrangements,
        default_arrangement: None,
    };
    let encoded = serde_json::to_string(&payload).map_err(|_| Diagnostic {
        kind: ErrorKind::Allocation,
        path: "$".into(),
        reason: "Cannot serialize the adapted song",
    })?;
    Song::parse(&encoded)
}
