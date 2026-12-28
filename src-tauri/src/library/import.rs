use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

pub const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_SONG_BYTES: usize = 128 * 1024;
pub const SAMPLE: &str = include_str!("sample.json");

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Songbook {
    text: String,
    songs: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SourceSong {
    text: String,
    #[serde(rename = "ID", default)]
    number: Value,
    #[serde(default)]
    guid: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    composer: String,
    #[serde(default)]
    copyright: String,
    #[serde(rename = "CCLI", default)]
    ccli: Value,
    #[serde(default, alias = "VerseSequence")]
    verse_order: Value,
    verses: Vec<Verse>,
}

#[derive(Deserialize)]
struct Verse {
    #[serde(rename = "ID", default)]
    id: Value,
    #[serde(rename = "Text", default)]
    text: String,
}

pub struct Song {
    pub key: String,
    pub title: String,
    pub number: String,
    pub author: String,
    pub composer: String,
    pub copyright: String,
    pub ccli: String,
    pub verses: Vec<String>,
}

pub struct Import {
    pub book: String,
    pub songs: Vec<Song>,
    pub invalid: u32,
    pub order_fallbacks: u32,
}

pub fn parse(input: &str) -> Result<Import, String> {
    if input.len() > MAX_BYTES {
        return Err("Songbook is larger than 8 MiB".into());
    }
    let input = input.trim_start_matches('\u{feff}');
    let book: Songbook = serde_json::from_str(input)
        .or_else(|_| serde_json::from_str(&normalize_export(input)))
        .map_err(|error| format!("Unreadable songbook: {error}"))?;

    let mut import = Import {
        book: book.text.trim().to_owned(),
        songs: Vec::new(),
        invalid: 0,
        order_fallbacks: 0,
    };
    if import.book.is_empty() {
        return Err("Missing songbook name".into());
    }
    for row in book.songs {
        let Ok(parsed) = serde_json::from_value::<SourceSong>(row) else {
            import.invalid += 1;
            continue;
        };
        let title = parsed.text.trim().to_owned();
        let (verses, fallback) = ordered_verses(parsed.verses, parsed.verse_order);
        if title.is_empty()
            || verses.is_empty()
            || verses.iter().map(String::len).sum::<usize>() > MAX_SONG_BYTES
        {
            import.invalid += 1;
            continue;
        }
        let number = identifier(&parsed.number);
        let key = if !parsed.guid.trim().is_empty() {
            format!("guid:{}", parsed.guid.trim())
        } else if !number.is_empty() {
            format!("number:{number}")
        } else {
            format!("title:{}", title.to_lowercase())
        };
        import.order_fallbacks += u32::from(fallback);
        import.songs.push(Song {
            key,
            title,
            number,
            author: parsed.author,
            composer: parsed.composer,
            copyright: parsed.copyright,
            ccli: identifier(&parsed.ccli),
            verses,
        });
    }
    if import.songs.is_empty() {
        return Err("The songbook contains no usable songs".into());
    }
    Ok(import)
}

fn identifier(value: &Value) -> String {
    match value {
        Value::String(value) => value.trim().to_owned(),
        Value::Number(value) => value.to_string(),
        _ => String::new(),
    }
}

fn ordered_verses(verses: Vec<Verse>, order: Value) -> (Vec<String>, bool) {
    let parts: Vec<_> = verses
        .into_iter()
        .filter_map(|verse| {
            let text = verse.text.trim();
            (!text.is_empty()).then(|| (identifier(&verse.id), text.to_owned()))
        })
        .collect();
    let sequence: Vec<String> = match &order {
        Value::Null => Vec::new(),
        Value::String(value) => value
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect(),
        Value::Array(values) => values.iter().map(identifier).collect(),
        _ => vec![String::new()],
    };
    if !sequence.is_empty() && sequence.len() <= 512 {
        let mut by_id = BTreeMap::new();
        for (id, text) in &parts {
            if !id.is_empty() {
                by_id
                    .entry(id.as_str())
                    .and_modify(|entry| *entry = None)
                    .or_insert(Some(text));
            }
        }
        let ordered = sequence
            .iter()
            .map(|id| by_id.get(id.as_str()).copied().flatten())
            .collect::<Option<Vec<_>>>();
        if let Some(ordered) = ordered
            && ordered.iter().map(|text| text.len()).sum::<usize>() <= MAX_SONG_BYTES
        {
            return (ordered.into_iter().cloned().collect(), false);
        }
    }
    (
        parts.into_iter().map(|(_, text)| text).collect(),
        !sequence.is_empty(),
    )
}

fn normalize_export(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '\\' => {
                    output.push(c);
                    if let Some(escaped) = chars.next() {
                        output.push(escaped);
                    }
                }
                '"' => {
                    output.push(c);
                    quoted = false;
                }
                '\r' if chars.peek() == Some(&'\n') => {}
                '\n' | '\r' => output.push_str("\\n"),
                '\t' => output.push_str("\\t"),
                c => output.push(c),
            }
        } else if c == '"' {
            quoted = true;
            output.push(c);
        } else if c.is_ascii_alphabetic() || c == '_' {
            let mut word = String::from(c);
            while chars
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ' '))
            {
                word.push(chars.next().unwrap());
            }
            if chars.peek() == Some(&':') {
                output.push('"');
                output.push_str(word.trim_end());
                output.push('"');
            } else {
                output.push_str(&word);
            }
        } else {
            output.push(c);
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_legacy_newlines_and_escaped_quotes_and_preserves_a_repeated_part() {
        let input = "\u{feff}{ Text:\"Próba\", Songs:[{Text:\"Mój \\\"test\\\"\", ID:21, \
            VerseOrder:\"V C C\", Verses:[{ID:\"V\",Text:\"Pierwsza linia\r\nDruga linia\"},\
            {ID:\"C\",Text:\"Powtórka\"}]}, {Text:\"Brak części\", Verses:[]}]}";
        let data = parse(input).unwrap();
        assert_eq!(data.book, "Próba");
        assert_eq!(data.invalid, 1);
        assert_eq!(data.order_fallbacks, 0);
        assert_eq!(data.songs[0].number, "21");
        assert_eq!(data.songs[0].title, "Mój \"test\"");
        assert_eq!(
            data.songs[0].verses,
            ["Pierwsza linia\nDruga linia", "Powtórka", "Powtórka"]
        );
    }

    #[test]
    fn flags_unrecognized_order_and_keeps_stored_parts() {
        let data = parse(r#"{"Text":"Próba","Songs":[{"Text":"Tytuł","VerseOrder":"unknown","Verses":[{"Text":"A"},{"Text":"B"}]}]}"#).unwrap();
        assert_eq!(data.order_fallbacks, 1);
        assert_eq!(data.songs[0].verses, ["A", "B"]);
        assert!(parse("{broken").is_err());
        assert!(parse(&" ".repeat(MAX_BYTES + 1)).is_err());
    }
}
