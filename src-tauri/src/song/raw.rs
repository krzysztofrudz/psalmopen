use super::{Diagnostic, ErrorKind};
use crate::{json_text, limits};
use serde_json::value::RawValue;
use std::collections::HashSet;

pub(super) fn check(input: &str) -> Result<(), Diagnostic> {
    if input.len() > limits::FILE_BYTES {
        return Err(Diagnostic::new(
            ErrorKind::Budget,
            "$",
            "Document exceeds 8 MiB",
        ));
    }
    // Limit nesting before asking serde_json to check the syntax of the borrowed value.
    check_depth(input)?;
    let raw: &RawValue = serde_json::from_str(input)
        .map_err(|error| Diagnostic::json(ErrorKind::Wire, &error, "Invalid JSON"))?;
    Cursor::new(raw.get(), true).value("$", true)
}

pub(super) fn check_source_members(raw: &RawValue) -> Result<(), Diagnostic> {
    let input = raw.get();
    if input.len() > limits::FILE_BYTES {
        return Err(Diagnostic::new(
            ErrorKind::Budget,
            "$",
            "Document exceeds 8 MiB",
        ));
    }
    check_depth(input)?;
    Cursor::new(input, false).value("$", false)
}

fn check_depth(input: &str) -> Result<(), Diagnostic> {
    let mut depth = 0_usize;
    let mut quoted = false;
    let mut bytes = input.bytes();
    while let Some(byte) = bytes.next() {
        match byte {
            b'\\' if quoted => {
                bytes.next();
            }
            b'"' => quoted = !quoted,
            b'{' | b'[' if !quoted => {
                depth += 1;
                if depth > 32 {
                    return Err(Diagnostic::new(
                        ErrorKind::Budget,
                        "$",
                        "Nesting exceeds 32",
                    ));
                }
            }
            b'}' | b']' if !quoted => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn schema_error(input: &str, error: &serde_json::Error) -> Diagnostic {
    // The pinned Serde deserializer reports byte positions. On failure only, reuse
    // the checked token boundaries to recover the deepest safe path at that position.
    let line_start: usize = input
        .split_inclusive('\n')
        .take(error.line().saturating_sub(1))
        .map(str::len)
        .sum();
    let offset = line_start + error.column().saturating_sub(1);
    let mut cursor = Cursor::new(input, true);
    cursor.location = Some(Location {
        remaining: input.len().saturating_sub(offset),
        path: None,
    });
    let _ = cursor.value("$", true);
    let mut path = cursor
        .location
        .and_then(|location| location.path)
        .unwrap_or_else(|| "$".into());

    // Serde's original error can contain names and values from the document.
    // Use fixed categories and append only known schema names to the path.
    let message = error.to_string();
    let reason = if let Some(field) = message
        .strip_prefix("missing field `")
        .and_then(|rest| rest.split('`').next())
    {
        path.push('.');
        path.push_str(safe_key(field));
        "Missing required field"
    } else if message.starts_with("unknown field ") {
        "Unknown object field"
    } else if message.starts_with("unknown variant ") {
        "Unknown enumerated value"
    } else if message.starts_with("invalid type:") || message.starts_with("expected value") {
        "Wrong JSON type"
    } else if message.starts_with("invalid length ") {
        "Invalid value length"
    } else if message.starts_with("invalid value:") || message.starts_with("number out of range") {
        "Value outside the supported range"
    } else {
        "Invalid value for this field"
    };
    Diagnostic::new(ErrorKind::Schema, path, reason)
}

// serde_json has checked the grammar. This pass only tracks boundaries, duplicate
// decoded keys, resource budgets and the raw spelling that a typed read would lose.
struct Cursor<'a> {
    rest: &'a str,
    canonical: bool,
    metadata: usize,
    lyrics: usize,
    location: Option<Location>,
}

struct Location {
    remaining: usize,
    path: Option<String>,
}

impl<'a> Cursor<'a> {
    fn new(rest: &'a str, canonical: bool) -> Self {
        Self {
            rest,
            canonical,
            metadata: 0,
            lyrics: 0,
            location: None,
        }
    }

    fn record_path(&mut self, start: usize, path: &str) {
        if let Some(location) = &mut self.location
            && location.path.is_none()
            && location.remaining <= start
            && location.remaining > self.rest.len()
        {
            location.path = Some(path.to_owned());
        }
    }

    fn skip_whitespace(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\n', '\r', '\t']);
    }

    fn string(&mut self, path: &str) -> Result<&'a RawValue, Diagnostic> {
        let mut bytes = self.rest.bytes().enumerate();
        bytes.next(); // Opening quote.
        while let Some((index, byte)) = bytes.next() {
            match byte {
                b'\\' => {
                    bytes.next();
                }
                b'"' => {
                    let (token, rest) = self.rest.split_at(index + 1);
                    self.rest = rest;
                    return serde_json::from_str(token).map_err(|_| {
                        Diagnostic::new(ErrorKind::Wire, path, "Invalid JSON string")
                    });
                }
                _ => {}
            }
        }
        Err(Diagnostic::new(
            ErrorKind::Wire,
            path,
            "Unterminated JSON string",
        ))
    }

    fn value(&mut self, path: &str, object_required: bool) -> Result<(), Diagnostic> {
        self.skip_whitespace();
        if object_required && !self.rest.starts_with('{') {
            return Err(Diagnostic::new(
                ErrorKind::Schema,
                path,
                "Expected an object",
            ));
        }
        let start = self.rest.len();
        let result = match self.rest.as_bytes().first() {
            Some(b'{') => self.object(path),
            Some(b'[') => self.array(path),
            Some(b'"') if self.canonical => self.text(path),
            Some(b'"') => self.string(path).map(|_| ()),
            _ => {
                let end = self
                    .rest
                    .find([',', '}', ']', ' ', '\n', '\r', '\t'])
                    .unwrap_or(self.rest.len());
                let (token, rest) = self.rest.split_at(end);
                self.rest = rest;
                if self.canonical && token == "null" {
                    return Err(Diagnostic::new(
                        ErrorKind::Schema,
                        path,
                        "Null is not allowed",
                    ));
                }
                if self.canonical
                    && path == "$.music.capo"
                    && matches!(token.as_bytes().first(), Some(b'-' | b'0'..=b'9'))
                    && !json_text::plain_integer(token)
                {
                    return Err(Diagnostic::new(
                        ErrorKind::Wire,
                        path,
                        "Expected a plain decimal integer token",
                    ));
                }
                Ok(())
            }
        };
        self.record_path(start, path);
        result
    }

    fn object(&mut self, path: &str) -> Result<(), Diagnostic> {
        self.rest = &self.rest[1..];
        let mut keys = HashSet::new();
        let mut key_bytes = 0;
        let max_key = if self.canonical { 64 } else { 1024 };
        let max_members = if self.canonical { 32 } else { 1024 };
        loop {
            self.skip_whitespace();
            if self.rest.starts_with('}') {
                self.rest = &self.rest[1..];
                return Ok(());
            }
            let start = self.rest.len();
            let raw = self.string(path)?;
            let key =
                json_text::decode(raw, max_key, false).map_err(|error| text_error(error, path))?;
            let member = format!("{path}.{}", safe_key(&key));
            self.record_path(start, &member);
            if keys.contains(&key) {
                return Err(Diagnostic::new(
                    ErrorKind::Wire,
                    member,
                    "Duplicate object member",
                ));
            }
            if keys.len() == max_members {
                return Err(Diagnostic::new(
                    ErrorKind::Schema,
                    path,
                    "Too many object members",
                ));
            }
            if !self.canonical {
                key_bytes = limits::add(
                    key_bytes,
                    key.len(),
                    limits::METADATA_BYTES,
                    "Object member names exceed 64 KiB",
                )
                .map_err(|reason| Diagnostic::new(ErrorKind::Budget, path, reason))?;
            }
            keys.try_reserve(1)
                .map_err(|_| Diagnostic::allocation(path))?;
            keys.insert(key);
            self.skip_whitespace();
            self.rest = &self.rest[1..]; // Colon.
            self.value(
                &member,
                self.canonical && matches!(member.as_str(), "$.origin" | "$.music"),
            )?;
            self.skip_whitespace();
            if self.rest.starts_with(',') {
                self.rest = &self.rest[1..];
            }
        }
    }

    fn array(&mut self, path: &str) -> Result<(), Diagnostic> {
        let maximum = match path.rsplit('.').next() {
            Some("alternateTitles") => 32,
            Some("credits") => 128,
            Some("arrangements") => 64,
            Some("order") => limits::ORDER_REFS,
            _ => limits::SLIDES,
        };
        self.rest = &self.rest[1..];
        let mut index = 0;
        loop {
            self.skip_whitespace();
            if self.rest.starts_with(']') {
                self.rest = &self.rest[1..];
                return Ok(());
            }
            if self.canonical && index == maximum {
                return Err(Diagnostic::new(
                    ErrorKind::Schema,
                    path,
                    "Too many array items",
                ));
            }
            self.value(
                &format!("{path}[{index}]"),
                self.canonical && matches!(path, "$.sections" | "$.credits" | "$.arrangements"),
            )?;
            index += 1;
            self.skip_whitespace();
            if self.rest.starts_with(',') {
                self.rest = &self.rest[1..];
            }
        }
    }

    fn text(&mut self, path: &str) -> Result<(), Diagnostic> {
        let token = self.string(path)?;
        let lyric = path
            .strip_prefix("$.sections[")
            .and_then(|rest| rest.split_once("].slides["))
            .is_some_and(|(section, slide)| {
                array_index(section) && slide.strip_suffix(']').is_some_and(array_index)
            });
        if lyric && token.get() == "\"\"" {
            return Err(Diagnostic::new(
                ErrorKind::Schema,
                path,
                "A slide cannot be empty",
            ));
        }
        let (used, max, reason) = if lyric {
            (
                &mut self.lyrics,
                limits::TEXT_BYTES,
                "Definitions exceed 128 KiB",
            )
        } else {
            (
                &mut self.metadata,
                limits::METADATA_BYTES,
                "Metadata exceeds 64 KiB",
            )
        };
        let mut previous_cr = false;
        let mut nonblank = false;
        for ch in json_text::scalars(token).map_err(|error| text_error(error, path))? {
            let ch = ch.map_err(|error| text_error(error, path))?;
            nonblank |= !ch.is_whitespace();
            if !(lyric && previous_cr && ch == '\n') {
                *used = limits::add(*used, ch.len_utf8(), max, reason)
                    .map_err(|reason| Diagnostic::new(ErrorKind::Budget, path, reason))?;
            }
            previous_cr = ch == '\r';
        }
        if lyric && !nonblank {
            return Err(Diagnostic::new(
                ErrorKind::Blank,
                path,
                "A slide cannot be blank",
            ));
        }
        Ok(())
    }
}

fn array_index(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn text_error(error: json_text::Error, path: &str) -> Diagnostic {
    match error {
        json_text::Error::Allocation => Diagnostic::allocation(path),
        json_text::Error::Limit => {
            Diagnostic::new(ErrorKind::Schema, path, "Object member name is too long")
        }
        json_text::Error::Invalid => Diagnostic::new(ErrorKind::Wire, path, "Invalid JSON string"),
    }
}

fn safe_key(key: &str) -> &str {
    match key {
        "modelVersion" | "title" | "alternateTitles" | "origin" | "format" | "bookId"
        | "bookTitle" | "songId" | "number" | "credits" | "role" | "name" | "language"
        | "copyright" | "ccli" | "music" | "key" | "capo" | "sections" | "id" | "kind"
        | "sourceId" | "translit" | "slides" | "arrangements" | "order" | "defaultArrangement" => {
            key
        }
        _ => "<member>",
    }
}
