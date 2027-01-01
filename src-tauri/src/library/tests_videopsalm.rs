use super::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const STRICT: &str = include_str!("fixtures/videopsalm-strict.json");
const LEGACY: &str = include_str!("fixtures/videopsalm-legacy.json");

fn book(song: Value) -> String {
    json!({"Text": "Fixture", "Songs": [song]}).to_string()
}

fn repeated(bytes: usize, count: usize) -> Value {
    json!({
        "Text": "Repeated", "Sequence": vec!["C"; count].join(" "),
        "Verses": [{"Tag": 1, "ID": 0, "Text": "x".repeat(bytes)}]
    })
}

fn simple() -> Value {
    json!({
        "Text": "Simple", "Sequence": "V1 C V2 C",
        "Verses": [
            {"ID": 1, "Text": "A"}, {"ID": 2, "Text": "B"},
            {"Tag": 1, "ID": 0, "Text": "C"}
        ]
    })
}

#[test]
fn vp1_vp2_strict_and_legacy_preserve_source_definitions_and_occurrences() {
    for source in [STRICT, LEGACY] {
        let batch = parse(source).unwrap();
        assert_eq!((batch.invalid, batch.order_rejected), (0, 0));
        assert_eq!(batch.songs[0].number, "18446744073709551616");
        assert_eq!(batch.songs[0].verse_ids, ["", "2", "0", "3"]);
        assert_eq!(
            batch.songs[0].order.as_deref(),
            Some([0, 2, 1, 2].as_slice())
        );
        assert_eq!(batch.songs[0].verses.len(), 4);
        assert_eq!(
            batch.songs[1].order.as_deref(),
            Some([0, 1, 2, 3].as_slice())
        );
        assert_ne!(batch.songs[1].verses[1], batch.songs[1].verses[3]);
        let equal = source.replace("Synthetic refrain B", "Synthetic refrain A");
        let batch = parse(&equal).unwrap();
        assert_eq!(batch.songs[1].verses[1], batch.songs[1].verses[3]);
        assert_eq!(
            batch.songs[1].order.as_deref(),
            Some([0, 1, 2, 3].as_slice())
        );
        assert_eq!(batch.songs[1].verses.len(), 4);
    }
}

#[test]
fn vp3_literal_orders_and_no_order_remain_unchanged() {
    for source in [STRICT, LEGACY] {
        let batch = parse(source).unwrap();
        let literal = &batch.songs[2];
        assert_eq!(literal.verse_ids, ["001", "1e2", "18446744073709551616"]);
        assert_eq!(literal.order.as_deref(), Some([0, 1, 2].as_slice()));
        assert!(batch.songs[3].order.is_none());
        assert_eq!(batch.songs[3].performance().len(), 2);
    }
    // Characterize the pre-change bug: removing the then-ignored field exposes
    // source order (including the unused verse), not the requested performance.
    let mut baseline: Value = serde_json::from_str(STRICT).unwrap();
    for song in baseline["Songs"].as_array_mut().unwrap() {
        song.as_object_mut().unwrap().remove("Sequence");
    }
    let batch = parse(&baseline.to_string()).unwrap();
    assert!(batch.songs[0].order.is_none());
    assert_eq!(
        batch.songs[0].performance().collect::<Vec<_>>(),
        [
            "First synthetic part",
            "Second synthetic part",
            "Synthetic refrain",
            "Unused synthetic part"
        ]
    );
    let mut unknown_tag = simple();
    unknown_tag.as_object_mut().unwrap().remove("Sequence");
    unknown_tag["Verses"][0]["Tag"] = json!({"unsupported": true});
    assert!(parse(&book(unknown_tag)).unwrap().songs[0].review.is_none());
}

#[test]
fn duplicate_sequence_and_tag_members_abort_before_staging() {
    for source in [
        r#"{"Text":"Book","Songs":[{"Text":"Title","Sequence":"V1","\u0053equence":"V1","Verses":[{"Text":"A"}]}]}"#,
        r#"{Text:"Book",Songs:[{Text:"Title",Sequence:"C",Verses:[{Text:"A",ID:0,Tag:1,"\u0054ag":1}]}]}"#,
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
fn vp4_ambiguous_missing_unknown_and_blank_parts_require_review() {
    let mut cases = Vec::new();
    let mut missing = simple();
    missing["Sequence"] = json!("V3");
    cases.push((missing, "orderUnresolved"));
    let mut no_refrain = simple();
    no_refrain["Verses"].as_array_mut().unwrap().pop();
    cases.push((no_refrain, "orderUnresolved"));
    let mut bilingual = simple();
    bilingual["Verses"]
        .as_array_mut()
        .unwrap()
        .push(json!({"ID": 1, "Text": "Other language"}));
    cases.push((bilingual, "orderUnresolved"));
    let mut multiple_absent = simple();
    multiple_absent["Verses"][0]
        .as_object_mut()
        .unwrap()
        .remove("ID");
    multiple_absent["Verses"][1]
        .as_object_mut()
        .unwrap()
        .remove("ID");
    cases.push((multiple_absent, "orderMarker"));
    let mut duplicate_refrains = simple();
    duplicate_refrains["Verses"]
        .as_array_mut()
        .unwrap()
        .push(json!({"Tag": 1, "ID": 0, "Text": "C"}));
    cases.push((duplicate_refrains, "orderUnresolved"));
    for position in 0..=3 {
        let mut blank = simple();
        blank["Verses"]
            .as_array_mut()
            .unwrap()
            .insert(position, json!({"Text": " \t"}));
        cases.push((blank, "orderBlank"));
    }
    for (case, reason) in cases {
        let batch = parse(&book(case)).unwrap();
        let song = &batch.songs[0];
        assert_eq!(batch.invalid, 0);
        assert!(song.order.is_none());
        assert_eq!(song.review.as_ref().unwrap().field, "Sequence");
        assert_eq!(song.review.as_ref().unwrap().reason, reason);
    }
}

#[test]
fn vp4_raw_marker_spelling_is_not_coerced_or_inferred() {
    for (tag, id) in [
        ("1", "\"0\""),
        ("\"1\"", "0"),
        ("1.0", "0"),
        ("1e0", "0"),
        ("1", "-0"),
        ("1", "0.0"),
        ("1", "0e0"),
        ("null", "0"),
        ("1", "null"),
        ("1", "2"),
        ("2", "0"),
        ("{}", "0"),
    ] {
        let source = format!(
            r#"{{"Text":"Book","Songs":[{{"Text":"Title","Sequence":"C","Verses":[{{"Tag":{tag},"ID":{id},"Text":"A"}}]}}]}}"#
        );
        assert!(parse(&source).unwrap().songs[0].review.is_some());
    }
    for id in ["\"1\"", "1.0", "1e0", "null", "10", "0"] {
        let source = format!(
            r#"{{"Text":"Book","Songs":[{{"Text":"Title","Sequence":"V1","Verses":[{{"ID":{id},"Text":"A"}}]}}]}}"#
        );
        let batch = parse(&source).unwrap();
        assert!(batch.songs[0].review.is_some());
        assert_eq!(
            batch.songs[0].verse_ids[0],
            if id == "null" {
                ""
            } else {
                id.trim_matches('"')
            }
        );
    }
    let absent =
        r#"{"Text":"Book","Songs":[{"Text":"Title","Sequence":"V1","Verses":[{"Text":"A"}]}]}"#;
    let batch = parse(absent).unwrap();
    assert!(batch.songs[0].review.is_none());
    assert_eq!(batch.songs[0].verse_ids, [""]);
}

#[test]
fn vp5_invalid_sequences_never_fall_back_to_valid_alternatives() {
    for sequence in [
        Value::Null,
        json!(""),
        json!(" \t\n"),
        json!(1),
        json!([]),
        json!({}),
        json!("v1"),
        json!("V102"),
        json!("V1,C"),
        json!("V1;C"),
        json!("V1\u{a0}C"),
        json!("V0"),
    ] {
        let mut song = simple();
        song["Sequence"] = sequence;
        song["VerseOrder"] = json!([1, 0, 2, 0]);
        let batch = parse(&book(song)).unwrap();
        assert_eq!(batch.order_rejected, 1);
        assert!(batch.songs[0].order.is_none());
        assert_eq!(batch.songs[0].review.as_ref().unwrap().field, "Sequence");
    }
    for (field, order) in [
        ("VerseOrder", json!([1, 2])),
        ("VerseSequence", json!(null)),
        ("VerseOrder", json!("missing")),
        ("Arrangements", json!([])),
    ] {
        let mut song = simple();
        song[field] = order;
        let batch = parse(&book(song)).unwrap();
        assert!(batch.songs[0].order.is_none());
        assert_eq!(batch.songs[0].review.as_ref().unwrap().field, field);
    }
    let mut equivalent = simple();
    equivalent["Sequence"] = json!("\tV1 C\nV2\rC ");
    equivalent["VerseOrder"] = json!([1, 0, 2, 0]);
    equivalent["VerseSequence"] = json!("1;0,2 0");
    assert_eq!(
        parse(&book(equivalent)).unwrap().songs[0].order.as_deref(),
        Some([0, 2, 1, 2].as_slice())
    );
}

#[test]
fn vp5_unsupported_sequence_field_names_always_hold_the_song() {
    let song = json!({
        "Text": "Fixture", "Sequence": "V2 V1",
        "Verses": [{"ID": 1, "Text": "A"}, {"ID": 2, "Text": "B"}]
    });
    let batch = parse(&book(song.clone())).unwrap();
    assert_eq!(batch.songs[0].order.as_deref(), Some([1, 0].as_slice()));
    assert_eq!(batch.order_rejected, 0);

    for (field, order) in [
        ("sequence", json!("V1 V2")),
        ("SEQUENCE", json!("V2 V1")),
        ("Sequences", json!(["V1 V2"])),
        ("sequences", Value::Null),
        ("verseorder", json!("V2 V1")),
    ] {
        for with_supported_order in [false, true] {
            let mut song = song.clone();
            if !with_supported_order {
                song.as_object_mut().unwrap().remove("Sequence");
            }
            song[field] = order.clone();
            let batch = parse(&book(song)).unwrap();
            assert_eq!((batch.invalid, batch.order_rejected), (0, 1));
            let held = &batch.songs[0];
            assert!(held.order.is_none());
            let review = held.review.as_ref().unwrap();
            assert_eq!(review.field, field);
            assert_eq!(review.reason, "orderUnsupported");
        }
    }
}

#[test]
fn positional_song_rows_are_skipped_in_strict_and_legacy_books() {
    let rows = r#"[
        {"Text":"Good","Verses":[{"Text":"A"}]},
        ["Bad",null,null,null,null,null,null,null,null,"V1",[{"Text":"X"}],null,null],
        {"Text":"Also good","Sequence":"V1","Verses":[{"Text":"B"}]}
    ]"#;
    for source in [
        format!(r#"{{"Text":"Book","Songs":{rows}}}"#),
        format!(r#"{{Text:"Book",Songs:{rows}}}"#),
    ] {
        let batch = parse(&source).unwrap();
        assert_eq!((batch.invalid, batch.order_rejected), (1, 0));
        assert_eq!(batch.songs.len(), 2);
        assert_eq!(batch.songs[0].performance().collect::<Vec<_>>(), ["A"]);
        assert_eq!(batch.songs[1].performance().collect::<Vec<_>>(), ["B"]);
    }
}

#[test]
fn positional_verses_skip_only_their_own_song() {
    let source = r#"{"Text":"Book","Songs":[
        {"Text":"Good","Verses":[{"Text":"A"}]},
        {"Text":"Bad","Sequence":"C","Verses":[[0,1,"X"]]},
        {"Text":"Also good","Sequence":"V1","Verses":[{"Text":"B"}]}
    ]}"#;
    let batch = parse(source).unwrap();
    assert_eq!((batch.invalid, batch.order_rejected), (1, 0));
    assert_eq!(batch.songs.len(), 2);
    assert_eq!(batch.songs[0].performance().collect::<Vec<_>>(), ["A"]);
    assert_eq!(batch.songs[1].performance().collect::<Vec<_>>(), ["B"]);
}

#[test]
fn vp6_expansion_boundaries_do_not_allocate_repeated_lyrics() {
    for (bytes, count, ready) in [(256, 512, true), (257, 512, false), (256, 513, false)] {
        let before = STAGED_DEFINITIONS.with(|count| count.get());
        let batch = parse(&book(repeated(bytes, count))).unwrap();
        assert_eq!(STAGED_DEFINITIONS.with(|count| count.get()) - before, 1);
        let song = &batch.songs[0];
        assert_eq!(song.verses.len(), 1);
        assert_eq!(song.review.is_none(), ready);
        if ready {
            assert_eq!(song.performance().len(), 512);
            assert_eq!(
                song.performance().map(str::len).sum::<usize>(),
                limits::TEXT_BYTES
            );
        } else {
            assert!(song.order.is_none());
            assert_eq!(song.review.as_ref().unwrap().reason, "orderLimit");
        }
    }
}

#[test]
fn sequence_metadata_includes_raw_tags_markers_and_decoded_tokens() {
    let mut song = repeated(1, 512);
    // Both equivalent orders are charged in the source; only one is stored.
    // Book, title, source ID, raw Tag, derived C marker and two sets of references.
    let used = "Fixture".len() + "Repeated".len() + 1 + 1 + 1 + 2 * 512;
    let padding = " ".repeat(limits::METADATA_BYTES - used);
    song["VerseOrder"] = json!(vec!["0"; 512]);
    song["VerseOrder"][0] = json!(format!("0{padding}"));
    let source = book(song.clone()).replace("C C", "C\\u0020C");
    assert!(parse(&source).unwrap().songs[0].review.is_none());
    song["VerseOrder"][0] = json!(format!("0{padding} "));
    let batch = parse(&book(song)).unwrap();
    assert_eq!(batch.songs[0].review.as_ref().unwrap().reason, "orderLimit");
}

#[test]
fn sequence_staging_boundary_precedes_definition_copies() {
    for song in [repeated(256, 512), repeated(257, 512)] {
        let input = song.to_string();
        let row: &RawValue = serde_json::from_str(&input).unwrap();
        let mut cost = 0;
        assert!(stage_song(row, row.get(), "Fixture", &mut cost).is_ok());
        let mut exact = limits::STAGING_BYTES - cost;
        assert!(stage_song(row, row.get(), "Fixture", &mut exact).is_ok());
        assert_eq!(exact, limits::STAGING_BYTES);
        let before = STAGED_DEFINITIONS.with(|count| count.get());
        let mut over = limits::STAGING_BYTES - cost + 1;
        assert!(matches!(
            stage_song(row, row.get(), "Fixture", &mut over),
            Err(RowError::Batch(_))
        ));
        assert_eq!(STAGED_DEFINITIONS.with(|count| count.get()), before);
    }
}

#[test]
fn sequence_does_not_bypass_input_definition_or_slide_budgets() {
    let mut input = book(repeated(1, 1));
    input.extend(std::iter::repeat_n(' ', limits::FILE_BYTES - input.len()));
    assert!(parse(&input).is_ok());
    input.push(' ');
    assert!(parse(&input).is_err());
    let mut exact = repeated(1, 1);
    exact["Verses"].as_array_mut().unwrap().push(json!({
        "ID": 2, "Text": "x".repeat(limits::TEXT_BYTES - 1)
    }));
    assert!(
        parse(&book(exact.clone())).unwrap().songs[0]
            .review
            .is_none()
    );
    exact["Verses"][1]["Text"] = json!("x".repeat(limits::TEXT_BYTES));
    let source = json!({"Text":"Fixture", "Songs":[exact, repeated(1, 1)]}).to_string();
    assert_eq!(parse(&source).unwrap().invalid, 1);
    let mut exact = repeated(1, 1);
    exact["Verses"]
        .as_array_mut()
        .unwrap()
        .extend((1..limits::SLIDES).map(|_| json!({"ID":2,"Text":"x"})));
    let batch = parse(&book(exact.clone())).unwrap();
    assert!(batch.songs[0].review.is_none());
    assert_eq!(batch.songs[0].verses.len(), limits::SLIDES);
    exact["Verses"]
        .as_array_mut()
        .unwrap()
        .push(json!({"ID":2,"Text":"x"}));
    let source = json!({"Text":"Fixture", "Songs":[exact, repeated(1, 1)]}).to_string();
    assert_eq!(parse(&source).unwrap().invalid, 1);
}

#[test]
fn sequence_reservation_failure_on_second_row_leaves_database_and_fts_empty() {
    let source = json!({"Text":"Fixture","Songs":[repeated(1, 1),repeated(1, 1)]}).to_string();
    for site in [
        Reservation::Definition,
        Reservation::Marker,
        Reservation::Sequence,
        Reservation::Order,
    ] {
        let mut db = rusqlite::Connection::open_in_memory().unwrap();
        super::super::initialize(&db).unwrap();
        FAIL_RESERVATION.with(|failure| failure.set(Some((site, 1))));
        assert_eq!(
            super::super::import_source(&mut db, &source)
                .err()
                .as_deref(),
            Some("Not enough memory")
        );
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

fn source_value_type(value: Option<&Value>) -> &'static str {
    match value {
        None => "absent",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
    }
}

fn structural_summary(book: &Value) -> String {
    let mut tokens = BTreeMap::new();
    let mut non_string_sequences = BTreeMap::new();
    let mut part_marker_types = BTreeMap::new();
    let mut blank_parts = 0;
    let mut malformed_parts = 0;
    for song in book["Songs"].as_array().into_iter().flatten() {
        let Some(sequence) = song.get("Sequence") else {
            continue;
        };
        if let Some(sequence) = sequence.as_str() {
            for token in sequence.split_ascii_whitespace() {
                let category = match token {
                    "C" => "C",
                    "V1" | "V2" | "V3" | "V4" | "V5" | "V6" | "V7" | "V8" | "V9" => "V1–V9",
                    _ => "unsupported",
                };
                *tokens.entry(category).or_insert(0) += 1;
            }
        } else {
            *non_string_sequences
                .entry(source_value_type(Some(sequence)))
                .or_insert(0) += 1;
        }
        for verse in song["Verses"].as_array().into_iter().flatten() {
            if !verse.is_object() {
                malformed_parts += 1;
                continue;
            }
            let tag_type = source_value_type(verse.get("Tag"));
            let id_type = source_value_type(verse.get("ID"));
            *part_marker_types.entry((tag_type, id_type)).or_insert(0) += 1;
            blank_parts += usize::from(verse["Text"].as_str().unwrap_or("").trim().is_empty());
        }
    }
    format!(
        "tokens={tokens:?} non_string_sequences={non_string_sequences:?} \
         part_marker_types_tag_id={part_marker_types:?} blank_parts={blank_parts} \
         malformed_parts={malformed_parts}"
    )
}

#[test]
fn local_structural_summary_reports_only_fixed_categories() {
    let source = json!({"Songs": [
        {"Sequence": "V1 C PRIVATE_TOKEN", "Verses": [
            {"Tag": {"PRIVATE_TAG": ["nested"]}, "ID": "PRIVATE_ID", "Text": "PRIVATE_TEXT"},
            {"Tag": 1, "ID": 0, "Text": "A"}
        ]},
        {"Sequence": ["PRIVATE_ARRAY"], "Verses": [[0, 1, "PRIVATE_PART"]]}
    ]});
    let summary = structural_summary(&source);
    assert!(!summary.contains("PRIVATE_"));
    assert!(summary.contains(r#"tokens={"C": 1, "V1–V9": 1, "unsupported": 1}"#));
    assert!(summary.contains(r#"non_string_sequences={"array": 1}"#));
    assert!(summary.contains(r#"("object", "string"): 1"#));
    assert!(summary.contains("malformed_parts=1"));
}

// Opt-in, read-only evidence. Never open the operator's database or print source content.
#[test]
#[ignore = "requires PSALMOPEN_VIDEOPSALM_BOOKS pointing to authorized local books"]
fn local_songbook_compatibility() {
    use super::super::{Library, export, stored_song, tests_v2::Fixture};

    let directory =
        std::env::var_os("PSALMOPEN_VIDEOPSALM_BOOKS").expect("local evidence directory");
    let mut files: Vec<_> = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name.ends_with(".json") && !name.contains("Recycle") && name != "roboczy.json"
        })
        .collect();
    files.sort();
    assert_eq!(
        files.len(),
        3,
        "expected exactly the three authorized books"
    );
    for (index, file) in files.iter().enumerate() {
        let input = std::fs::read_to_string(file).unwrap();
        let batch = parse(&input).unwrap_or_else(|_| panic!("Could not parse book {index}"));
        let mut reasons = BTreeMap::new();
        for song in &batch.songs {
            if let Some(review) = &song.review {
                *reasons
                    .entry(review.detail.split(" (").next().unwrap().to_owned())
                    .or_insert(0) += 1;
            }
        }
        println!(
            "book={index} ready={} review={} invalid={} unresolved_sequences={} unmapped={} reasons={reasons:?}",
            batch.songs.len() - batch.order_rejected as usize,
            batch.order_rejected,
            batch.invalid,
            batch
                .songs
                .iter()
                .filter(|song| song.review.as_ref().is_some_and(|r| r.field == "Sequence"))
                .count(),
            batch.unmapped,
        );
        // Use the ordinary staging and confirmation paths on a fresh, disposable profile.
        let profile = Fixture::new();
        let library = Library::new(profile.db());
        let preview = library
            .stage(&input)
            .unwrap_or_else(|_| panic!("Could not stage book {index}"));
        assert_eq!(
            (
                preview.ready,
                preview.review,
                preview.invalid,
                preview.unmapped
            ),
            (
                batch.songs.len() as u32 - batch.order_rejected,
                batch.order_rejected,
                batch.invalid,
                batch.unmapped
            )
        );
        let summary = library
            .finish(preview.token.parse().unwrap(), Some(true))
            .unwrap_or_else(|_| panic!("Could not import book {index}"));
        let summary = summary.unwrap();
        assert_eq!(
            (
                summary.imported,
                summary.retained_for_review,
                summary.invalid,
                summary.duplicates
            ),
            (preview.ready, preview.review, preview.invalid, 0)
        );
        println!(
            "book={index} isolated_commit_ready={} retained_review={} invalid={} duplicates={}",
            summary.imported, summary.retained_for_review, summary.invalid, summary.duplicates,
        );
        drop(library);

        let normalized = normalize_export(input.trim_start_matches('\u{feff}'))
            .unwrap_or_else(|_| panic!("Could not normalize book {index}"));
        let value: Value = serde_json::from_str(&normalized.text)
            .unwrap_or_else(|_| panic!("Could not read the structure of book {index}"));
        println!("book={index} {}", structural_summary(&value));

        Library::new(profile.db())
            .with_db(|db| {
                let mut counts = [0; 2];
                let mut positional_trace_checked = false;
                for song in &batch.songs {
                    let id = local_song_id(db, &batch.book, song)?;
                    let displayed = if song.review.is_some() {
                        let review = super::super::review_parts(db, id)?;
                        let mut session = crate::presentation::Session::default();
                        let request = session.begin_preview();
                        let preview = session.review_preview(request, id.to_string(), review)?.unwrap();
                        assert!(preview.library.is_none());
                        assert_eq!(preview.slide_count as usize, song.verses.len());
                        super::super::store::inspection(db, id, false)?.0
                    } else {
                        stored_song(db, id)?.verses
                    };
                    assert!(displayed.iter().all(|text| !text.trim().is_empty()
                        && super::super::inline::plain(text) == *text));
                    let Some(order) = &song.order else { continue };
                    let row = &value["Songs"][song.source_index as usize];
                    let Some(sequence) = row["Sequence"].as_str() else { continue };
                    let positional = order.iter().copied().eq(0..song.verses.len());
                    let mode = usize::from(!positional);
                    counts[mode] += 1;
                    if positional && positional_trace_checked {
                        continue;
                    }
                    let tokens: Vec<_> = sequence.split_ascii_whitespace().collect();
                    let refrains: Vec<_> = tokens.iter().enumerate()
                        .filter_map(|(position, &token)| (token == "C").then_some(position))
                        .collect();
                    if positional && refrains.len() < 2 {
                        continue;
                    }
                    check_local_trace(db, id, song, order, row, &tokens)?;
                    if let [first, second, ..] = refrains.as_slice() {
                        assert_eq!(order[*first] == order[*second], !positional);
                    }
                    let source_parts: Vec<_> = order.iter().take(12).map(|part| part + 1).collect();
                    let refrain_parts: Vec<_> =
                        refrains.iter().take(12).map(|&position| order[position] + 1).collect();
                    println!(
                        "book={index} positional={positional} definitions={} occurrences={} source_parts_prefix={source_parts:?} refrain_parts_prefix={refrain_parts:?}",
                        song.verses.len(), order.len()
                    );
                    positional_trace_checked |= positional;
                }
                println!("book={index} positional_orders={} unique_reference_orders={}", counts[0], counts[1]);

                if let Some(song) = batch.songs.iter().find(|song| song.review.is_some()) {
                    let id = local_song_id(db, &batch.book, song)?;
                    assert!(stored_song(db, id).is_err());
                    let mut original = Vec::new();
                    export::original(db, id, false, &mut original)?;
                    assert!(original == song.review.as_ref().unwrap().original.as_bytes());
                }
                Ok(())
            })
            .unwrap_or_else(|_| panic!("Could not verify reopened book {index}"));
    }
}

fn local_song_id(db: &rusqlite::Connection, book: &str, song: &Song) -> Result<i64, String> {
    super::super::store::source_match(db, book, song)
        .map_err(|_| "Cannot read isolated source identity".to_owned())?
        .map(|(id, _, _)| id)
        .ok_or_else(|| "Missing isolated source record".into())
}

fn check_local_trace(
    db: &rusqlite::Connection,
    id: i64,
    source: &Song,
    order: &[usize],
    row: &Value,
    tokens: &[&str],
) -> Result<(), String> {
    use super::super::stored_song;
    use crate::{contracts::LiveOrigin, presentation::Session};

    let stored = stored_song(db, id)?;
    let parts = row["Verses"].as_array().unwrap();
    assert_eq!(parts.len(), source.verses.len());
    assert_eq!(stored.verses.len(), tokens.len());
    let mut session = Session::default();
    let request = session.begin_library_play();
    assert!(
        session
            .play_library(request, id.to_string(), stored, 0)
            .unwrap()
    );
    for (position, (&token, &part)) in tokens.iter().zip(order).enumerate() {
        let definition = &parts[part];
        if token == "C" {
            assert!(definition["Tag"].as_u64() == Some(1));
            assert!(definition["ID"].as_u64() == Some(0));
        } else {
            assert!(definition.get("Tag").is_none());
            let verse = token
                .strip_prefix('V')
                .and_then(|digits| digits.parse::<u64>().ok());
            if definition.get("ID").is_none() {
                assert!(part == 0 && token == "V1");
            } else {
                assert!(verse.is_some() && definition["ID"].as_u64() == verse);
            }
        }
        let expected = super::super::inline::plain(&source.verses[part])
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        assert!(session.audience().slide.text == expected);
        assert!(
            matches!(session.operator().live_origin, LiveOrigin::Library { occurrence, .. }
            if occurrence.order_position == position as u32 && occurrence.slide_index == 0)
        );
        if position + 1 < order.len() {
            assert!(
                session
                    .apply(crate::contracts::PresentationAction::Next)
                    .unwrap()
            );
        }
    }
    assert!(!session.operator().can_next);
    Ok(())
}
