use super::*;
use crate::limits;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

const CONTRACT: &str =
    "../openspec/changes/archive/2027-01-01-establish-canonical-song-model/contract";

fn fixture(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(CONTRACT)
            .join(name),
    )
    .unwrap()
}

fn example(name: &str) -> String {
    fixture(&format!("examples/{name}.json"))
}

#[derive(Deserialize)]
struct Case {
    name: String,
    example: String,
    expect: String,
    set: BTreeMap<String, Value>,
}

fn classification(source: &str) -> &'static str {
    Song::parse(source)
        .err()
        .map_or("valid", |error| error.kind.as_str())
}

#[test]
fn all_contract_vectors_match_their_classifications() {
    let cases: Vec<Case> = serde_json::from_str(&fixture("cases.json")).unwrap();
    assert_eq!(cases.len(), 30);
    for case in cases {
        let mut document: Value = serde_json::from_str(&example(&case.example)).unwrap();
        for (path, value) in case.set {
            let mut keys = path.split('.').peekable();
            let mut parent = &mut document;
            while let Some(key) = keys.next() {
                if keys.peek().is_none() {
                    if let Ok(index) = key.parse::<usize>() {
                        parent[index] = value;
                    } else {
                        parent[key] = value;
                    }
                    break;
                }
                parent = if let Ok(index) = key.parse::<usize>() {
                    &mut parent[index]
                } else {
                    &mut parent[key]
                };
            }
        }
        assert_eq!(
            classification(&document.to_string()),
            case.expect,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
struct WireCase {
    token: String,
    expect: String,
}

#[test]
fn capo_spelling_is_checked_on_the_original_tokens() {
    let cases: Vec<WireCase> = serde_json::from_str(&fixture("wire-cases.json")).unwrap();
    assert_eq!(cases.len(), 10);
    let personal = example("personal");
    let prefix = personal.trim_end().strip_suffix('}').unwrap();
    for case in cases {
        let source = format!(r#"{prefix}, "music": {{ "capo": {} }} }}"#, case.token);
        assert_eq!(
            raw::check(&source).is_err(),
            case.expect == "wire",
            "{}",
            case.token
        );
        assert_eq!(classification(&source), case.expect, "{}", case.token);
    }
}

#[test]
fn duplicate_object_names_are_rejected_after_escape_decoding() {
    let personal = example("personal");
    for duplicate in [r#""title": "Equal","#, r#""ti\u0074le": "Equal","#] {
        let source = personal.replacen('{', &format!("{{{duplicate}"), 1);
        let error = Song::parse(&source).err().unwrap();
        assert_eq!(error.kind.as_str(), "wire");
        assert_eq!(error.path, "$.title");
    }
    let section = personal.replace(r#""id": "s1""#, r#""id": "s1", "i\u0064": "s1""#);
    let error = Song::parse(&section).err().unwrap();
    assert_eq!(error.kind.as_str(), "wire");
    assert_eq!(error.path, "$.sections[0].id");
    let unknown = personal.replacen('{', r#"{"unknown":{"secret":1,"secret":1},"#, 1);
    let error = Song::parse(&unknown).err().unwrap();
    assert_eq!(error.kind.as_str(), "wire");
    assert!(!error.path.contains("secret"));
}

#[test]
fn millions_of_empty_slides_are_rejected_in_preflight() {
    let mut slides = "\"\",".repeat(4_999);
    slides.push_str("\"\"");
    let mut input = r#"{"modelVersion":"draft-1","title":"Fixture","origin":{"format":"personal"},"arrangements":[],"sections":["#.to_owned();
    use std::fmt::Write;
    for index in 0..500 {
        if index != 0 {
            input.push(',');
        }
        write!(
            input,
            r#"{{"id":"s{index}","kind":"lyrics","slides":[{slides}]}}"#
        )
        .unwrap();
    }
    input.push_str("]}");
    assert!(input.len() < limits::FILE_BYTES);
    let before = DRAFT_READS.with(|count| count.get());
    let error = Song::parse(&input).err().unwrap();
    assert_eq!(
        DRAFT_READS.with(|count| count.get()),
        before,
        "Draft was deserialized before rejection"
    );
    assert_eq!(error.kind, ErrorKind::Schema);
    assert_eq!(error.path, "$.sections[0].slides[0]");
}

#[test]
fn whitespace_only_decoded_lyrics_are_rejected_in_preflight() {
    let input = r#"{"sections":[{"kind":"lyrics","slides":[" \n\u00a0"]}]}"#;
    let error = raw::check(input).expect_err("blank decoded lyric");
    assert_eq!(error.kind, ErrorKind::Blank);
    assert_eq!(error.path, "$.sections[0].slides[0]");
}

#[test]
fn structural_errors_report_safe_field_paths_and_categories() {
    let input = r#"{
        "modelVersion":"draft-1","title":"🎵","origin":{"format":"personal"},
        "sections":[{"id":"s1","kind":"private marker","slides":["Fixture"]}],
        "arrangements":[]
    }"#;
    for (source, path, reason) in [
        (
            input.to_owned(),
            "$.sections[0].kind",
            "Unknown enumerated value",
        ),
        (
            input.replace(r#""private marker""#, "false"),
            "$.sections[0].kind",
            "Wrong JSON type",
        ),
        (
            input.replace(r#""kind":"private marker","#, ""),
            "$.sections[0].kind",
            "Missing required field",
        ),
        (
            input.replace(
                r#""kind":"private marker","#,
                r#""kind":"lyrics","private key":"private value","#,
            ),
            "$.sections[0].<member>",
            "Unknown object field",
        ),
        (
            input
                .replace(r#""kind":"private marker""#, r#""kind":"lyrics""#)
                .replace(
                    r#""arrangements":[]"#,
                    r#""arrangements":[],"music":{"capo":9999}"#,
                ),
            "$.music.capo",
            "Value outside the supported range",
        ),
    ] {
        let error = Song::parse(&source).err().unwrap();
        assert_eq!(error.kind, ErrorKind::Schema);
        assert_eq!(error.path, path);
        assert_eq!(error.reason, reason);
        assert!(!error.to_string().contains("private"));
    }
}

#[test]
fn closed_objects_do_not_admit_nulls_or_serde_sequence_shorthand() {
    let mut document: Value = serde_json::from_str(&example("personal")).unwrap();
    document["origin"] = json!(["personal", null, null, null, null]);
    assert_eq!(classification(&document.to_string()), "schema");
    document["origin"] = json!({"format": "personal"});
    document["music"] = json!(["G", 0]);
    assert_eq!(classification(&document.to_string()), "schema");
    document["sections"][0] = json!([
        "s1",
        "lyrics",
        "verse",
        "source",
        "pl",
        "pl-Latn",
        ["Verse"]
    ]);
    document["music"] = json!({"key": "G"});
    assert_eq!(classification(&document.to_string()), "schema");
    document["music"] = json!({"key": "G", "capo": null});
    assert_eq!(classification(&document.to_string()), "schema");
}

#[test]
fn local_revision_is_checked_and_never_part_of_the_song_payload() {
    let revision = LocalRevision::INITIAL;
    assert_eq!(revision.checked_next().unwrap().get(), 2);
    assert!(LocalRevision(u64::MAX).checked_next().is_none());
    let mut document: Value = serde_json::from_str(&example("personal")).unwrap();
    document["revision"] = json!(revision.get());
    assert_eq!(classification(&document.to_string()), "schema");
}

#[test]
fn choosing_an_order_preserves_positions_and_definition_search_text() {
    let song = Song::parse(&example("orders")).unwrap();
    let long = song.resolve(None).unwrap();
    let short = song.resolve(Some("short")).unwrap();
    assert_eq!(long.arrangement, Some("long"));
    assert_eq!(short.arrangement, Some("short"));
    assert_eq!(
        long.occurrences.iter().map(|o| o.text).collect::<Vec<_>>(),
        ["Żółć\nWiersz drugi", "Refren", "Druga", "Refren"]
    );
    assert_eq!(long.occurrences[1].order_position, 1);
    assert_eq!(long.occurrences[3].order_position, 3);
    assert_eq!(
        song.resolve(Some("removed")).unwrap().arrangement,
        Some("long")
    );
    let lyrics = song.lyrics_for_index();
    assert!(lyrics.contains("Poza kolejnością"));
    assert_eq!(lyrics.matches("Refren").count(), 1);
}

#[test]
fn instruments_and_split_slides_preserve_authored_coordinates() {
    let variants = Song::parse(&example("variants")).unwrap();
    assert_eq!(
        variants.resolve(None).err().unwrap().kind.as_str(),
        "selection"
    );
    let pl = variants.resolve(Some("pl")).unwrap();
    assert_eq!(
        pl.occurrences
            .iter()
            .map(|o| (o.order_position, o.text))
            .collect::<Vec<_>>(),
        [(1, "Wstęp"), (2, "Jeden")]
    );
    assert_eq!(
        variants.resolve(Some("en")).unwrap().occurrences[0].text,
        "One"
    );
    assert!(variants.lyrics_for_index().contains("Test"));
    let split = Song::parse(&example("split")).unwrap();
    let resolved = split.resolve(None).unwrap();
    assert_eq!(
        resolved
            .occurrences
            .iter()
            .map(|o| (o.order_position, o.slide_index))
            .collect::<Vec<_>>(),
        [(0, 0), (0, 1), (1, 0), (2, 0), (2, 1)]
    );
    let legacy = Song::parse(&example("legacy")).unwrap();
    let slides = legacy.resolve(None).unwrap();
    assert_eq!(slides.occurrences[0].text, slides.occurrences[1].text);
    assert_ne!(
        slides.occurrences[0].order_position,
        slides.occurrences[1].order_position
    );
}

#[test]
fn text_normalizes_and_attribution_round_trips_outside_audience_slides() {
    let mut document: Value = serde_json::from_str(&example("personal")).unwrap();
    document["origin"]["songId"] = json!(" external id: 🎵 ");
    document["sections"][0]["slides"][0] = json!("Line 1\r\n  Line 2\rLine 3");
    document["music"] = json!({"capo": -1, "key": "G♭"});
    document["credits"] = json!([{"name":"Writer", "role":"words"}, {"name":"Translator","role":"translation","language":"PL"}]);
    document["copyright"] = json!("Private attribution");
    let song = Song::parse(&document.to_string()).unwrap();
    let serialized = serde_json::to_string(song.payload()).unwrap();
    let again = Song::parse(&serialized).unwrap();
    assert_eq!(song.payload(), again.payload());
    assert_eq!(
        again.payload().origin.song_id.as_deref(),
        Some(" external id: 🎵 ")
    );
    assert_eq!(
        again.resolve(None).unwrap().occurrences[0].text,
        "Line 1\n  Line 2\nLine 3"
    );
    assert!(!again.lyrics_for_index().contains("Private attribution"));
    assert!(!again.lyrics_for_index().contains("Translator"));
    let exposed = serde_json::to_value(again.resolve(None).unwrap().occurrences).unwrap();
    assert_eq!(
        exposed[0],
        json!({"orderPosition": 0, "slideIndex": 0, "text": "Line 1\n  Line 2\nLine 3"})
    );
}

#[test]
fn checks_projected_limits_before_expanding_any_arrangement() {
    let mut document: Value = serde_json::from_str(&example("personal")).unwrap();
    document["sections"] = json!([{"id":"c", "kind":"lyrics", "slides":["x".repeat(256)]}]);
    document["arrangements"] = json!([{"id":"exact", "order": vec!["c"; 512]}]);
    let song = Song::parse(&document.to_string()).unwrap();
    assert_eq!(song.resolve(None).unwrap().occurrences.len(), 512);
    document["sections"][0]["slides"][0] = json!("x".repeat(257));
    assert_eq!(classification(&document.to_string()), "budget");
    document["arrangements"][0]["order"] = json!(vec!["c"; 513]);
    assert_eq!(classification(&document.to_string()), "schema");
    document["arrangements"][0]["order"] = json!(["c"]);
    document["sections"][0]["slides"] = json!(vec!["x"; 5000]);
    assert_eq!(classification(&document.to_string()), "valid");
    document["arrangements"][0]["order"] = json!(["c", "c"]);
    assert_eq!(classification(&document.to_string()), "budget");
}

#[test]
fn metadata_and_unused_definitions_have_independent_aggregate_budgets() {
    let mut document = json!({
        "modelVersion": "draft-1", "title": "Title", "origin": {"format": "personal"},
        "sections": [
            {"id": "a", "kind": "lyrics", "slides": ["a".repeat(limits::TEXT_BYTES / 2)]},
            {"id": "b", "kind": "lyrics", "slides": ["b".repeat(limits::TEXT_BYTES / 2)]}
        ],
        "arrangements": [{"id": "short", "order": ["a"]}]
    });
    document["credits"] = json!(vec![json!({"name": "x".repeat(512), "role": "words"}); 123]);
    let metadata = 123 * (512 + "words".len())
        + [
            "draft-1", "Title", "personal", "a", "lyrics", "b", "lyrics", "short", "a",
        ]
        .iter()
        .map(|value| value.len())
        .sum::<usize>();
    let padding = limits::METADATA_BYTES - metadata;
    document["copyright"] = json!("c".repeat(padding));
    assert_eq!(classification(&document.to_string()), "valid");
    document["copyright"] = json!("c".repeat(padding + 1));
    let error = Song::parse(&document.to_string()).err().unwrap();
    assert_eq!(error.kind.as_str(), "budget");
    assert_eq!(error.reason, "Metadata exceeds 64 KiB");
    document["copyright"] = json!("c".repeat(padding));
    document["sections"][1]["slides"][0] = json!("b".repeat(limits::TEXT_BYTES / 2 + 1));
    let error = Song::parse(&document.to_string()).err().unwrap();
    assert_eq!(error.kind.as_str(), "budget");
    assert_eq!(error.path, "$.sections[1].slides[0]");
}

#[test]
fn bounds_depth_before_parsing_nested_arrays() {
    let nested = |arrays| {
        format!(
            r#"{{"extra":{}0{}}}"#,
            "[".repeat(arrays),
            "]".repeat(arrays)
        )
    };
    assert!(raw::check(&nested(31)).is_ok());
    assert_eq!(raw::check(&nested(32)).unwrap_err().kind, ErrorKind::Budget);
}
