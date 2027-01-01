use crate::contracts::{Slide, SlidePage};
use serde::Serialize;
use std::{
    borrow::Cow,
    io::{self, Write},
};

pub const LIMIT: usize = 1024 * 1024;
// Space for Tauri's callback/event wrapper and the command/page envelope.
pub const PAYLOAD: usize = LIMIT - 4096;

struct Counter(usize);

impl Write for Counter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        // The postMessage fallback wraps large JSON objects/arrays in JSON.parse('…')
        // and prefixes each backslash and apostrophe in the JSON with a backslash.
        // Count that extra layer even on transports that send JSON directly.
        let escapes = bytes
            .iter()
            .filter(|&&byte| matches!(byte, b'\\' | b'\''))
            .count();
        self.0 = self
            .0
            .checked_sub(bytes.len() + escapes)
            .ok_or_else(|| io::Error::other("IPC budget exceeded"))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn size(value: &impl Serialize, budget: usize) -> Option<usize> {
    let mut counter = Counter(budget);
    serde_json::to_writer(&mut counter, value).ok()?;
    Some(budget - counter.0)
}

pub fn checked<T: Serialize>(value: T) -> Result<T, String> {
    size(&value, PAYLOAD).ok_or("Response exceeds the IPC limit")?;
    Ok(value)
}

pub fn page<'a>(
    source: impl Iterator<Item = Result<Cow<'a, Slide>, &'static str>>,
    offset: u32,
) -> Result<SlidePage, String> {
    let mut budget = PAYLOAD - 64; // Page fields, array delimiters and next offset.
    let mut slides = Vec::new();
    let mut next_offset = None;
    for slide in source {
        let slide = slide?;
        let Some(bytes) = size(slide.as_ref(), budget.saturating_sub(1)) else {
            if slides.is_empty() {
                return Err("Slide exceeds the IPC limit".into());
            }
            next_offset = Some(offset + slides.len() as u32);
            break;
        };
        budget -= bytes + 1;
        slides.try_reserve(1).map_err(|_| "Not enough memory")?;
        slides.push(match slide {
            Cow::Borrowed(value) => crate::presentation::copy_slide(value)?,
            Cow::Owned(value) => value,
        });
    }
    checked(SlidePage {
        slides,
        next_offset,
    })
}

#[cfg(test)]
pub(crate) fn callback_script(value: &impl Serialize) -> String {
    let json = serde_json::to_string(value).unwrap();
    let mut escaped = String::new();
    for ch in json.chars() {
        if matches!(ch, '\\' | '\'') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    format!("window.__TAURI_INTERNALS__.runCallback(4294967295, JSON.parse('{escaped}'))")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_fit_the_complete_tauri_postmessage_callback() {
        let slides: Vec<_> = (0..3)
            .map(|id| Slide {
                id,
                entry: id,
                name: "Fixture".into(),
                omitted: false,
                title: "Fixture".into(),
                text: "\\".repeat(crate::limits::TEXT_BYTES),
            })
            .collect();
        let mut offset = 0;
        loop {
            let page = page(
                slides
                    .iter()
                    .skip(offset as usize)
                    .map(|slide| Ok(Cow::Borrowed(slide))),
                offset,
            )
            .unwrap();
            assert!(callback_script(&page).len() <= LIMIT);
            assert_eq!(page.slides.len(), 1);
            assert_eq!(page.slides[0].id, offset);
            match page.next_offset {
                Some(next) => offset = next,
                None => {
                    assert_eq!(offset as usize + page.slides.len(), slides.len());
                    break;
                }
            }
        }
    }

    #[test]
    fn bounded_writer_counts_escaping_at_exact_and_over_budget() {
        let value = "\u{1}🎵".repeat(100);
        assert_eq!(size(&value, 1102), Some(1102));
        assert_eq!(size(&value, 1101), None);
        assert_eq!(size(&"'\\", 8), Some(8));
        assert!(checked("x".repeat(PAYLOAD - 2)).is_ok());
        assert!(checked("x".repeat(PAYLOAD - 1)).is_err());
    }
}
