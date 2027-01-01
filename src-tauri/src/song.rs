//! The validated internal song document. Storage and Tauri adapters live outside this module.

mod raw;
#[cfg(test)]
mod tests;
mod validate;

use serde::{Deserialize, Serialize};
use std::fmt;

/// Check decoded JSON member names before a foreign adapter maps or ignores any fields.
pub fn check_source_members(raw: &serde_json::value::RawValue) -> Result<(), Diagnostic> {
    raw::check_source_members(raw)
}

pub fn arrangement_index<'a>(
    ids: impl ExactSizeIterator<Item = &'a str> + Clone,
    saved: Option<&str>,
    default: Option<&str>,
) -> Option<usize> {
    let find = |target: &str| ids.clone().position(|id| id == target);
    if ids.len() <= 1 {
        Some(0)
    } else {
        saved.and_then(find).or_else(|| default.and_then(find))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    Wire,
    Schema,
    Budget,
    Blank,
    SectionId,
    ArrangementId,
    Reference,
    Default,
    Implicit,
    NoSlides,
    Selection,
    Allocation,
}

impl ErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wire => "wire",
            Self::Schema => "schema",
            Self::Budget => "budget",
            Self::Blank => "blank",
            Self::SectionId => "section-id",
            Self::ArrangementId => "arrangement-id",
            Self::Reference => "reference",
            Self::Default => "default",
            Self::Implicit => "implicit",
            Self::NoSlides => "no-slides",
            Self::Selection => "selection",
            Self::Allocation => "allocation",
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub kind: ErrorKind,
    pub path: String,
    pub reason: &'static str,
}

impl Diagnostic {
    fn new(kind: ErrorKind, path: impl Into<String>, reason: &'static str) -> Self {
        Self {
            kind,
            path: path.into(),
            reason,
        }
    }

    fn json(kind: ErrorKind, error: &serde_json::Error, reason: &'static str) -> Self {
        Self::new(
            kind,
            format!("$ (line {}, column {})", error.line(), error.column()),
            reason,
        )
    }

    fn allocation(path: &str) -> Self {
        Self::new(ErrorKind::Allocation, path, "Not enough memory")
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.path, self.reason)
    }
}

impl std::error::Error for Diagnostic {}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LocalRevision(u64);

impl LocalRevision {
    pub const INITIAL: Self = Self(1);

    pub const fn get(self) -> u64 {
        self.0
    }

    pub fn checked_next(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Draft {
    pub model_version: ModelVersion,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternate_titles: Option<Vec<String>>,
    pub origin: Origin,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits: Option<Vec<Credit>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copyright: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ccli: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub music: Option<Music>,
    pub sections: Vec<Section>,
    pub arrangements: Vec<Arrangement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_arrangement: Option<String>,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ModelVersion {
    #[serde(rename = "draft-1")]
    Draft1,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Origin {
    pub format: OriginFormat,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub song_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OriginFormat {
    Personal,
    Legacy,
    VideoPsalm,
    OpenLyrics,
    OpenSong,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Credit {
    pub name: String,
    pub role: CreditRole,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CreditRole {
    Words,
    Music,
    WordsAndMusic,
    Translation,
    Arrangement,
    Unspecified,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Music {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capo: Option<i8>,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub kind: SectionKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<SectionRole>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slides: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SectionKind {
    Lyrics,
    Instrument,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SectionRole {
    Verse,
    Chorus,
    PreChorus,
    Bridge,
    Intro,
    Ending,
    Other,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Arrangement {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub order: Vec<String>,
}

struct Plan {
    sections: Vec<usize>,
    slide_count: usize,
}

pub struct Song {
    draft: Draft,
    plans: Vec<Plan>,
}

pub struct ResolvedSong<'a> {
    pub title: &'a str,
    pub arrangement: Option<&'a str>,
    pub occurrences: Vec<ResolvedOccurrence<'a>>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedOccurrence<'a> {
    pub order_position: usize,
    pub slide_index: usize,
    pub text: &'a str,
}

#[cfg(test)]
thread_local! {
    static DRAFT_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Song {
    pub fn parse(input: &str) -> Result<Self, Diagnostic> {
        raw::check(input)?;
        #[cfg(test)]
        DRAFT_READS.with(|count| count.set(count.get() + 1));
        let mut draft: Draft =
            serde_json::from_str(input).map_err(|error| raw::schema_error(input, &error))?;
        validate::fields(&mut draft)?;
        let plans = validate::plans(&draft)?;
        Ok(Self { draft, plans })
    }

    pub fn payload(&self) -> &Draft {
        &self.draft
    }

    /// Definition order, including unused sections. Repeating an arrangement reference
    /// does not add another copy to the search text.
    pub fn lyrics_for_index(&self) -> String {
        let mut text = String::new();
        for slide in self
            .draft
            .sections
            .iter()
            .flat_map(|section| section.slides.iter().flatten())
        {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(slide);
        }
        text
    }

    pub fn resolve(&self, saved: Option<&str>) -> Result<ResolvedSong<'_>, Diagnostic> {
        let arrangements = &self.draft.arrangements;
        let selected = arrangement_index(
            arrangements
                .iter()
                .map(|arrangement| arrangement.id.as_str()),
            saved,
            self.draft.default_arrangement.as_deref(),
        )
        .ok_or_else(|| {
            Diagnostic::new(
                ErrorKind::Selection,
                "$.arrangements",
                "Select an arrangement",
            )
        })?;
        let plan = &self.plans[selected];
        let mut occurrences = Vec::new();
        occurrences
            .try_reserve_exact(plan.slide_count)
            .map_err(|_| Diagnostic::allocation("$.arrangements"))?;
        for (order_position, &index) in plan.sections.iter().enumerate() {
            let slides = self.draft.sections[index].slides.iter().flatten();
            occurrences.extend(
                slides
                    .enumerate()
                    .map(|(slide_index, text)| ResolvedOccurrence {
                        order_position,
                        slide_index,
                        text,
                    }),
            );
        }
        Ok(ResolvedSong {
            title: &self.draft.title,
            arrangement: arrangements
                .get(selected)
                .map(|arrangement| arrangement.id.as_str()),
            occurrences,
        })
    }
}
