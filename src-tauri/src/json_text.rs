use serde_json::value::RawValue;
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Limit,
    Allocation,
}

pub fn plain_integer(token: &str) -> bool {
    if token == "0" {
        return true;
    }
    let digits = token.strip_prefix('-').unwrap_or(token).as_bytes();
    matches!(digits.first(), Some(b'1'..=b'9')) && digits.iter().all(u8::is_ascii_digit)
}

fn content(raw: &RawValue) -> Result<&str, Error> {
    raw.get()
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or(Error::Invalid)
}

pub fn scalars(
    raw: &RawValue,
) -> Result<impl Iterator<Item = Result<char, Error>> + Clone + '_, Error> {
    let mut chars = content(raw)?.chars();
    Ok(std::iter::from_fn(move || {
        Some(match chars.next()? {
            '\\' => escape(&mut chars),
            ch => Ok(ch),
        })
    }))
}

fn hexadecimal(chars: &mut std::str::Chars<'_>) -> Result<u32, Error> {
    (0..4).try_fold(0, |value, _| {
        let digit = chars
            .next()
            .and_then(|ch| ch.to_digit(16))
            .ok_or(Error::Invalid)?;
        Ok(value * 16 + digit)
    })
}

fn escape(chars: &mut std::str::Chars<'_>) -> Result<char, Error> {
    Ok(match chars.next().ok_or(Error::Invalid)? {
        ch @ ('"' | '\\' | '/') => ch,
        'b' => '\u{8}',
        'f' => '\u{c}',
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'u' => {
            let first = hexadecimal(chars)?;
            let code = if (0xd800..=0xdbff).contains(&first) {
                if chars.next() != Some('\\') || chars.next() != Some('u') {
                    return Err(Error::Invalid);
                }
                let second = hexadecimal(chars)?;
                if !(0xdc00..=0xdfff).contains(&second) {
                    return Err(Error::Invalid);
                }
                0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
            } else {
                first
            };
            char::from_u32(code).ok_or(Error::Invalid)?
        }
        _ => return Err(Error::Invalid),
    })
}

/// Check the decoded UTF-8 length from a borrowed JSON token before allocating.
/// For fields that are trimmed, even escaped padding is never copied.
pub fn decode(raw: &RawValue, budget: usize, trim: bool) -> Result<Cow<'_, str>, Error> {
    let original = content(raw)?;
    if !original.contains('\\') {
        let value = if trim { original.trim() } else { original };
        return (value.len() <= budget)
            .then_some(Cow::Borrowed(value))
            .ok_or(Error::Limit);
    }

    let chars = scalars(raw)?;
    let mut position = 0;
    let mut start = None;
    let mut end = 0;
    for ch in chars.clone() {
        let ch = ch?;
        if !trim || !ch.is_whitespace() {
            let first = *start.get_or_insert(position);
            end = position + ch.len_utf8();
            if end - first > budget {
                return Err(Error::Limit);
            }
        }
        position += ch.len_utf8();
    }
    let Some(start) = start else {
        return Ok(Cow::Borrowed(""));
    };
    let mut value = String::new();
    value
        .try_reserve_exact(end - start)
        .map_err(|_| Error::Allocation)?;
    #[cfg(test)]
    RESERVED.with(|bytes| bytes.set(bytes.get() + value.capacity()));
    let mut position = 0;
    for ch in chars {
        if position == end {
            break;
        }
        let ch = ch?;
        if position >= start {
            value.push(ch);
        }
        position += ch.len_utf8();
    }
    Ok(Cow::Owned(value))
}

#[cfg(test)]
thread_local! {
    static RESERVED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_escaped_token_is_rejected_without_decoded_allocation() {
        for (size, budget, trim) in [
            (900 * 1024, 128 * 1024, false),
            (2 * 1024 * 1024, 640, true),
        ] {
            let raw = format!(r#""{}\n""#, "x".repeat(size));
            let token = serde_json::from_str::<&RawValue>(&raw).unwrap();
            let before = RESERVED.with(|bytes| bytes.get());
            assert_eq!(decode(token, budget, trim), Err(Error::Limit));
            assert_eq!(RESERVED.with(|bytes| bytes.get()), before);
        }
    }

    #[test]
    fn counts_surrogate_pairs_and_does_not_allocate_escaped_padding() {
        let raw = format!(r#""{}\ud83c\udfb5\t""#, r"\u0020".repeat(20_000));
        let token = serde_json::from_str::<&RawValue>(&raw).unwrap();
        let before = RESERVED.with(|bytes| bytes.get());
        assert_eq!(decode(token, 3, true), Err(Error::Limit));
        assert_eq!(RESERVED.with(|bytes| bytes.get()), before);
        assert_eq!(decode(token, 4, true).unwrap(), "🎵");
        assert_eq!(RESERVED.with(|bytes| bytes.get()) - before, 4);
    }
}
