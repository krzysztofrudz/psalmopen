use super::{Diagnostic, Draft, ErrorKind, Plan, SectionKind};
use crate::limits;
use std::collections::{HashMap, HashSet};

fn schema(path: &str, reason: &'static str) -> Diagnostic {
    Diagnostic::new(ErrorKind::Schema, path, reason)
}

fn text(value: &str, max: usize, path: &str, nonblank: bool) -> Result<(), Diagnostic> {
    if value.is_empty() || value.chars().take(max + 1).count() > max {
        return Err(schema(path, "Invalid string length"));
    }
    if nonblank && value.trim().is_empty() {
        return Err(Diagnostic::new(
            ErrorKind::Blank,
            path,
            "Text cannot be blank",
        ));
    }
    Ok(())
}

fn optional(value: Option<&str>, max: usize, path: &str, nonblank: bool) -> Result<(), Diagnostic> {
    if let Some(value) = value {
        text(value, max, path, nonblank)?;
    }
    Ok(())
}

fn identifier(value: &str, path: &str) -> Result<(), Diagnostic> {
    if value.len() > 64
        || !value
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err(schema(path, "Invalid local identifier"));
    }
    Ok(())
}

fn language(value: Option<&str>, path: &str) -> Result<(), Diagnostic> {
    if let Some(value) = value {
        let mut pieces = value.split('-');
        let first = pieces.next().unwrap_or_default();
        if value.len() > 63
            || !(2..=8).contains(&first.len())
            || !first.bytes().all(|byte| byte.is_ascii_alphabetic())
            || !pieces.all(|part| {
                (1..=8).contains(&part.len())
                    && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
            })
        {
            return Err(schema(path, "Invalid language tag"));
        }
    }
    Ok(())
}

pub(super) fn fields(draft: &mut Draft) -> Result<(), Diagnostic> {
    text(&draft.title, 160, "$.title", true)?;
    draft.title = draft.title.trim().to_owned();

    if let Some(titles) = &draft.alternate_titles {
        if titles.is_empty() {
            return Err(schema(
                "$.alternateTitles",
                "Expected at least one alternate title",
            ));
        }
        for (index, title) in titles.iter().enumerate() {
            text(title, 160, &format!("$.alternateTitles[{index}]"), true)?;
        }
    }
    optional(
        draft.origin.book_id.as_deref(),
        512,
        "$.origin.bookId",
        true,
    )?;
    optional(
        draft.origin.book_title.as_deref(),
        160,
        "$.origin.bookTitle",
        true,
    )?;
    optional(
        draft.origin.song_id.as_deref(),
        512,
        "$.origin.songId",
        true,
    )?;
    optional(draft.origin.number.as_deref(), 64, "$.origin.number", true)?;
    optional(draft.copyright.as_deref(), 4096, "$.copyright", false)?;
    optional(draft.ccli.as_deref(), 64, "$.ccli", true)?;
    if let Some(credits) = &draft.credits {
        if credits.is_empty() {
            return Err(schema("$.credits", "Expected at least one credit"));
        }
        for (index, credit) in credits.iter().enumerate() {
            text(&credit.name, 512, &format!("$.credits[{index}].name"), true)?;
            language(
                credit.language.as_deref(),
                &format!("$.credits[{index}].language"),
            )?;
        }
    }
    if let Some(music) = &draft.music {
        if music.key.is_none() && music.capo.is_none() {
            return Err(schema("$.music", "Expected a key or capo"));
        }
        optional(music.key.as_deref(), 32, "$.music.key", true)?;
        if music.capo.is_some_and(|capo| !(-1..=24).contains(&capo)) {
            return Err(schema("$.music.capo", "Capo must be between -1 and 24"));
        }
    }

    if draft.sections.is_empty() {
        return Err(schema("$.sections", "Expected at least one definition"));
    }
    for (index, section) in draft.sections.iter_mut().enumerate() {
        let path = format!("$.sections[{index}]");
        identifier(&section.id, &format!("{path}.id"))?;
        optional(
            section.source_id.as_deref(),
            512,
            &format!("{path}.sourceId"),
            true,
        )?;
        language(section.language.as_deref(), &format!("{path}.language"))?;
        language(section.translit.as_deref(), &format!("{path}.translit"))?;
        if section.translit.is_some() && section.language.is_none() {
            return Err(schema(
                &format!("{path}.translit"),
                "Transliteration requires a language",
            ));
        }
        match (&section.kind, &mut section.slides) {
            (SectionKind::Lyrics, Some(slides)) if !slides.is_empty() => {
                for (index, slide) in slides.iter_mut().enumerate() {
                    text(
                        slide,
                        limits::TEXT_BYTES,
                        &format!("{path}.slides[{index}]"),
                        true,
                    )?;
                    if slide.contains('\r') {
                        *slide = slide.replace("\r\n", "\n").replace('\r', "\n");
                    }
                }
            }
            (SectionKind::Lyrics, _) => {
                return Err(schema(
                    &format!("{path}.slides"),
                    "Lyrics require at least one slide",
                ));
            }
            (SectionKind::Instrument, None) if section.language.is_none() => {}
            (SectionKind::Instrument, _) => {
                return Err(schema(
                    &path,
                    "An instrument marker cannot have slides or a language",
                ));
            }
        }
    }

    if let Some(default) = &draft.default_arrangement {
        identifier(default, "$.defaultArrangement")?;
    }
    for (index, arrangement) in draft.arrangements.iter().enumerate() {
        let path = format!("$.arrangements[{index}]");
        identifier(&arrangement.id, &format!("{path}.id"))?;
        optional(
            arrangement.name.as_deref(),
            160,
            &format!("{path}.name"),
            true,
        )?;
        if arrangement.order.is_empty() {
            return Err(schema(
                &format!("{path}.order"),
                "Expected at least one section reference",
            ));
        }
        for (index, target) in arrangement.order.iter().enumerate() {
            identifier(target, &format!("{path}.order[{index}]"))?;
        }
    }
    Ok(())
}

pub(super) fn plans(draft: &Draft) -> Result<Vec<Plan>, Diagnostic> {
    let mut sections = HashMap::new();
    sections
        .try_reserve(draft.sections.len())
        .map_err(|_| Diagnostic::allocation("$.sections"))?;
    for (index, section) in draft.sections.iter().enumerate() {
        if sections.insert(section.id.as_str(), index).is_some() {
            return Err(Diagnostic::new(
                ErrorKind::SectionId,
                format!("$.sections[{index}].id"),
                "Duplicate section identifier",
            ));
        }
    }
    let mut arrangements = HashSet::new();
    arrangements
        .try_reserve(draft.arrangements.len())
        .map_err(|_| Diagnostic::allocation("$.arrangements"))?;
    for (index, arrangement) in draft.arrangements.iter().enumerate() {
        if !arrangements.insert(arrangement.id.as_str()) {
            return Err(Diagnostic::new(
                ErrorKind::ArrangementId,
                format!("$.arrangements[{index}].id"),
                "Duplicate arrangement identifier",
            ));
        }
    }
    if draft
        .default_arrangement
        .as_deref()
        .is_some_and(|id| !arrangements.contains(id))
    {
        return Err(Diagnostic::new(
            ErrorKind::Default,
            "$.defaultArrangement",
            "Unknown default arrangement",
        ));
    }

    let mut plans = Vec::new();
    plans
        .try_reserve_exact(draft.arrangements.len().max(1))
        .map_err(|_| Diagnostic::allocation("$.arrangements"))?;
    if draft.arrangements.is_empty() {
        let first = &draft.sections[0];
        if draft.sections.iter().any(|section| {
            section.kind != SectionKind::Lyrics
                || section.language != first.language
                || section.translit != first.translit
        }) {
            return Err(Diagnostic::new(
                ErrorKind::Implicit,
                "$.sections",
                "Source order requires lyrics with one shared language and transliteration",
            ));
        }
        plans.push(plan(
            draft,
            "$.sections",
            (0..draft.sections.len()).map(Ok),
        )?);
    } else {
        for (index, arrangement) in draft.arrangements.iter().enumerate() {
            let path = format!("$.arrangements[{index}].order");
            let order = arrangement.order.iter().enumerate().map(|(index, id)| {
                sections.get(id.as_str()).copied().ok_or_else(|| {
                    Diagnostic::new(
                        ErrorKind::Reference,
                        format!("{path}[{index}]"),
                        "Unknown section reference",
                    )
                })
            });
            plans.push(plan(draft, &path, order)?);
        }
    }
    Ok(plans)
}

fn plan(
    draft: &Draft,
    path: &str,
    order: impl ExactSizeIterator<Item = Result<usize, Diagnostic>>,
) -> Result<Plan, Diagnostic> {
    let mut sections = Vec::new();
    sections
        .try_reserve_exact(order.len())
        .map_err(|_| Diagnostic::allocation(path))?;
    let (mut slide_count, mut lyrics, mut materialized) = (0_usize, 0, 0);
    let title_bytes = 2 * draft.title.len() + " · ".len();
    let charge = |used, bytes, max, reason| {
        limits::add(used, bytes, max, reason)
            .map_err(|reason| Diagnostic::new(ErrorKind::Budget, path, reason))
    };
    for section in order {
        let section = section?;
        sections.push(section);
        for slide in draft.sections[section].slides.iter().flatten() {
            slide_count = charge(
                slide_count,
                1,
                limits::SLIDES,
                "Performance exceeds 5000 slides",
            )?;
            lyrics = charge(
                lyrics,
                slide.len(),
                limits::TEXT_BYTES,
                "Expanded lyrics exceed 128 KiB",
            )?;
            let numbered_title = title_bytes + slide_count.ilog10() as usize + 1;
            materialized = charge(
                materialized,
                slide.len() + numbered_title,
                limits::SONG_BYTES,
                "Materialized song exceeds 8 MiB",
            )?;
        }
    }
    if slide_count == 0 {
        return Err(Diagnostic::new(
            ErrorKind::NoSlides,
            path,
            "The arrangement has no audience slide",
        ));
    }
    Ok(Plan {
        sections,
        slide_count,
    })
}
