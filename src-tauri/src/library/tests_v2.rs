use super::*;
use crate::{
    contracts::{LiveOrigin, PresentationAction as Action, PreviewTarget},
    presentation::Session,
};
use serde_json::{Value as Json, json};
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) struct Fixture(PathBuf);

impl Fixture {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "psalmopen-library-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&directory).unwrap();
        Self(directory)
    }

    pub(super) fn db(&self) -> PathBuf {
        self.0.join("library.sqlite")
    }

    fn mixed_v1(&self) {
        let db = Connection::open(self.db()).unwrap();
        store::initialize_v1(&db).unwrap();
        legacy(&db, 4, "Stable", r#"["Żółć","Żółć"]"#);
        legacy(&db, 8, &"x".repeat(161), r#"["Reviewable"]"#);
        legacy(&db, 11, "Other", r#"["Line"]"#);
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn legacy(db: &Connection, id: i64, title: &str, lyrics: &str) {
    db.execute(
        "INSERT INTO songs(id,book,source_key,title,number,author,composer,copyright,ccli,verses)
         VALUES (?1,'Book','number:'||?1,?2,?1,'Author','Composer','Rights','7',?3)",
        params![id, title, lyrics],
    )
    .unwrap();
    store::index(
        db,
        id,
        title,
        &id.to_string(),
        "Author Composer",
        "original index",
    )
    .unwrap();
}

fn read_payload(db: &Connection, id: i64) -> Json {
    let payload: String = db
        .query_row("SELECT payload FROM song_data WHERE id=?", [id], |row| {
            row.get(0)
        })
        .unwrap();
    serde_json::from_str(&payload).unwrap()
}

#[test]
fn vp1_vp2_reopened_sequences_keep_definitions_and_occurrences_in_playback() {
    let fixture = Fixture::new();
    let source = include_str!("fixtures/videopsalm-strict.json");
    let library = Library::new(fixture.db());
    let preview = library.stage(source).unwrap();
    assert_eq!((preview.ready, preview.review, preview.invalid), (4, 0, 0));
    let summary = library
        .finish(preview.token.parse().unwrap(), Some(false))
        .unwrap()
        .unwrap();
    assert_eq!(summary.imported, 4);
    drop(library);

    Library::new(fixture.db())
        .with_db(|db| {
            store::rebuild(db).map_err(|error| error.to_string())?;
            let unused = search(db, "Unused synthetic part", 0)?.songs;
            assert_eq!(unused.len(), 1);
            assert_eq!(unused[0].title, "Repeated reference");

            for (hit, expected_order, expected_slides) in [
                (
                    &unused[0],
                    ["s1", "s3", "s2", "s3"],
                    [
                        "First synthetic part",
                        "Synthetic refrain",
                        "Second synthetic part",
                        "Synthetic refrain",
                    ],
                ),
                (
                    &search(db, "Expanded source", 0)?.songs[0],
                    ["s1", "s2", "s3", "s4"],
                    [
                        "Synthetic opening",
                        "Synthetic refrain A",
                        "Synthetic middle",
                        "Synthetic refrain B",
                    ],
                ),
            ] {
                let id = hit.id.parse().unwrap();
                let payload = read_payload(db, id);
                assert_eq!(payload["arrangements"].as_array().unwrap().len(), 1);
                assert_eq!(payload["arrangements"][0]["order"], json!(expected_order));
                assert_eq!(payload["sections"].as_array().unwrap().len(), 4);
                assert!(payload["sections"][0].get("sourceId").is_none());
                if hit.id == unused[0].id {
                    assert_eq!(payload["sections"][2]["sourceId"], "0");
                    assert_eq!(payload["sections"][3]["sourceId"], "3");
                } else {
                    assert_eq!(payload["sections"][1]["sourceId"], "0");
                    assert_eq!(payload["sections"][3]["sourceId"], "0");
                }

                let song = stored_song(db, id)?;
                let mut session = Session::default();
                let first_queued = session.enqueue(&song.title, &song.verses).unwrap();
                let request = session.begin_preview();
                let preview = session
                    .select_preview(
                        request,
                        PreviewTarget::Library {
                            song_id: hit.id.clone(),
                            index: 1,
                        },
                        Some(song),
                    )
                    .unwrap()
                    .unwrap();
                let page = session.slide_page(true, &preview.revision, 0)?.unwrap();
                let preview_text: Vec<_> = page
                    .slides
                    .iter()
                    .map(|slide| slide.text.as_str())
                    .collect();
                assert_eq!(preview_text, expected_slides);
                let queue_revision = session.bootstrap().queue_revision;
                let page = session.slide_page(false, &queue_revision, 0)?.unwrap();
                let queued: Vec<_> = page
                    .slides
                    .iter()
                    .filter(|slide| slide.id >= first_queued)
                    .collect();
                let queue_text: Vec<_> = queued.iter().map(|slide| slide.text.as_str()).collect();
                assert_eq!(queue_text, expected_slides);
                assert_ne!(queued[1].id, queued[3].id);

                let binding = preview.library.unwrap();
                for position in [3, 1] {
                    let action = if position == 3 {
                        Action::LibraryPart {
                            snapshot: binding.snapshot.clone(),
                            index: position,
                        }
                    } else {
                        Action::PublishPreview {
                            revision: preview.revision.clone(),
                        }
                    };
                    assert!(session.apply(action).unwrap());
                    assert_eq!(
                        session.audience().slide.text,
                        expected_slides[position as usize]
                    );
                    assert!(matches!(
                        session.operator().live_origin,
                        LiveOrigin::Library { identity, index, occurrence }
                        if identity == binding.identity && index == position
                            && occurrence.order_position == position && occurrence.slide_index == 0
                    ));
                }
                assert!(session.apply(Action::Next).unwrap());
                assert_eq!(session.audience().slide.text, expected_slides[2]);
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn vp7_mixed_sequences_preserve_only_confirmed_rows_and_original_after_restart() {
    let fixture = Fixture::new();
    let library = Library::new(fixture.db());
    let held = "{Text:\"Held\",ID:7,Sequence:\"V1 C V102\",Verses:[\
                {Text:\"First retained\r\nline\"},{ID:0,Tag:1,Text:\"Retained refrain\"}]}";
    let source = format!(
        r#"{{Text:"Book",Songs:[{{Text:"Ready",ID:6,Sequence:"V1",Verses:[{{Text:"Playable"}}]}},
            {held},{{Text:"Blank",Verses:[{{Text:" "}}]}}]}}"#
    );
    let preview = library.stage(&source).unwrap();
    assert_eq!((preview.ready, preview.review, preview.invalid), (1, 1, 1));
    let review = preview.items[1].review.as_ref().unwrap();
    assert_eq!(
        (review.reason.as_str(), review.field.as_str()),
        ("orderToken", "Songs[1].Sequence")
    );
    let inspected = library
        .inspect_incoming(preview.token.parse().unwrap(), 1)
        .unwrap();
    assert_eq!(inspected.review.unwrap().field, review.field);
    assert!(
        library
            .finish(preview.token.parse().unwrap(), None)
            .unwrap()
            .is_none()
    );
    assert!(!fixture.db().exists());

    let preview = library.stage(&source).unwrap();
    let summary = library
        .finish(preview.token.parse().unwrap(), Some(false))
        .unwrap()
        .unwrap();
    assert_eq!(
        (summary.imported, summary.skipped_review, summary.invalid),
        (1, 1, 1)
    );
    library
        .with_db(|db| {
            assert!(search(db, "Retained refrain", 0)?.songs.is_empty());
            Ok(())
        })
        .unwrap();

    let preview = library.stage(&source).unwrap();
    let summary = library
        .finish(preview.token.parse().unwrap(), Some(true))
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            summary.duplicates,
            summary.retained_for_review,
            summary.invalid
        ),
        (1, 1, 1)
    );
    drop(library);

    Library::new(fixture.db())
        .with_db(|db| {
            let hit = search(db, "Retained refrain", 0)?.songs.remove(0);
            let review = hit.review.unwrap();
            assert_eq!(
                (review.state.as_str(), review.field.as_str()),
                ("order_review", "Sequence")
            );
            let held_id = hit.id.parse().unwrap();
            let mut original = Vec::new();
            export::original(db, held_id, false, &mut original)?;
            assert_eq!(original, held.as_bytes());
            // Preview, enqueue and direct Live all read through this playback gate.
            assert!(stored_song(db, held_id).is_err());
            let copy = store::copy_review(db, held_id, "Corrected", &[2, 1, 2])?;
            assert_ne!(copy, held_id);
            assert_eq!(read_payload(db, copy)["origin"]["format"], "personal");
            let correction = [
                "Retained refrain",
                "First retained\nline",
                "Retained refrain",
            ];
            assert_eq!(stored_song(db, copy)?.verses, correction);
            assert_eq!(import_source(db, &source)?.duplicates, 2);
            assert_eq!(stored_song(db, copy)?.verses, correction);
            original.clear();
            export::original(db, held_id, false, &mut original)?;
            assert_eq!(original, held.as_bytes());
            assert!(stored_song(db, held_id).is_err());
            Ok(())
        })
        .unwrap();
}

#[test]
fn vp7_reimport_cannot_repair_or_replace_a_pre_sequence_record() {
    let fixture = Fixture::new();
    let library = Library::new(fixture.db());
    let new = json!({
        "Text":"Existing","ID":6,"Sequence":"V2 V1 C C","Verses":[
            {"Text":"First"},{"ID":2,"Text":"Second"},{"Tag":1,"ID":0,"Text":"Refrain"}
        ]
    });
    let mut previous = new.clone();
    previous.as_object_mut().unwrap().remove("Sequence");
    library
        .with_db(|db| {
            assert_eq!(
                import_source(db, &fixture_book(vec![previous]))?.imported,
                1
            );
            let before = read_payload(db, 1);
            assert_eq!(stored_song(db, 1)?.verses, ["First", "Second", "Refrain"]);
            for sequence in ["V2 V1 C C", "V102"] {
                let mut incoming = new.clone();
                incoming["Sequence"] = json!(sequence);
                let batch = import::parse(&fixture_book(vec![incoming]))?;
                let summary = commit_import(db, &batch, true)?;
                assert_eq!(
                    (
                        summary.duplicates,
                        summary.imported,
                        summary.retained_for_review
                    ),
                    (1, 0, 0)
                );
                assert_eq!(read_payload(db, 1), before);
                assert_eq!(stored_song(db, 1)?.verses, ["First", "Second", "Refrain"]);
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn vp8_vp9_music_survives_reload_without_changing_projection() {
    let fixture = Fixture::new();
    let library = Library::new(fixture.db());
    let unicode_key = "🎵".repeat(32);
    let cases = [
        (r#""Cm""#.to_owned(), "1", Some("Cm"), Some(1)),
        (r#"" G ""#.to_owned(), "-1", Some(" G "), Some(-1)),
        (
            json!(unicode_key).to_string(),
            "0",
            Some(unicode_key.as_str()),
            Some(0),
        ),
        (r#""\u0044""#.to_owned(), "24", Some("D"), Some(24)),
        (json!("X".repeat(33)).to_string(), "-2", None, None),
        (r#"" \t ""#.to_owned(), "25", None, None),
        ("null".into(), "1.0", None, None),
        (r#""D""#.to_owned(), "1e0", Some("D"), None),
        ("[]".into(), "-0", None, None),
        ("9".into(), r#""1""#, None, None),
        ("{}".into(), "true", None, None),
        (json!("🎵".repeat(33)).to_string(), "null", None, None),
    ];
    let rows = cases
        .iter()
        .enumerate()
        .map(|(index, (key, capo, _, _))| {
            format!(
                r#"{{"Text":"Music case {index}","Key":{key},"Capo":{capo},"Sequence":"V1 C C",
            "Verses":[{{"Text":"Synthetic line"}},{{"Tag":1,"ID":0,"Text":"Synthetic repeat"}}]}}"#
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let source = format!(r#"{{"Text":"Book","Songs":[{rows}]}}"#);
    let preview = library.stage(&source).unwrap();
    assert_eq!(
        (preview.ready, preview.review, preview.invalid),
        (cases.len() as u32, 0, 0)
    );
    let omitted = cases
        .iter()
        .map(|(_, _, key, capo)| u32::from(key.is_none()) + u32::from(capo.is_none()))
        .sum::<u32>();
    assert_eq!(preview.unmapped, omitted);
    assert_eq!(preview.details.len(), 12);
    let summary = library
        .finish(preview.token.parse().unwrap(), Some(false))
        .unwrap()
        .unwrap();
    assert_eq!(summary.imported, cases.len() as u32);
    drop(library);

    Library::new(fixture.db())
        .with_db(|db| {
            for (index, (_, _, key, capo)) in cases.iter().enumerate() {
                let id = (index + 1) as i64;
                let payload = read_payload(db, id);
                if key.is_none() && capo.is_none() {
                    assert!(payload.get("music").is_none());
                } else {
                    let music = payload["music"].as_object().unwrap();
                    assert_eq!(music.get("key").and_then(Json::as_str), *key);
                    assert_eq!(music.get("capo").and_then(Json::as_i64), *capo);
                    assert_eq!(
                        music.len(),
                        usize::from(key.is_some()) + usize::from(capo.is_some())
                    );
                }

                let song = stored_song(db, id)?;
                let mut session = Session::default();
                let request = session.begin_library_play();
                assert!(
                    session
                        .play_library(request, id.to_string(), song, 0)
                        .unwrap()
                );
                assert_eq!(session.audience().slide.text, "Synthetic line");
                for _ in 0..2 {
                    assert!(session.apply(Action::Next).unwrap());
                    assert_eq!(session.audience().slide.text, "Synthetic repeat");
                }
                assert!(!session.operator().can_next);
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn vp9_counts_unmapped_field_occurrences_separately_from_song_states() {
    let source = fixture_book(vec![
        json!({"Text":"Ready","Sequence":"C","Key":"Cm","Capo":1,"Style":true,
            "Verses":[{"ID":0,"Tag":1,"Text":"Repeated","Duration":2}]}),
        json!({"Text":"Unordered","Verses":[{"ID":0,"Tag":1,"Text":"No sequence"}]}),
        json!({"Text":"Held","Key":"G","Sequence":"C V2","Verses":[
            {"ID":0,"Tag":1,"Text":"Known marker"},{"ID":2,"Tag":2,"Text":"Unknown marker"}
        ]}),
        json!({"Text":"Invalid","Verses":[]}),
    ]);
    let fixture = Fixture::new();
    let preview = Library::new(fixture.db()).stage(&source).unwrap();
    assert_eq!(
        (
            preview.ready,
            preview.review,
            preview.invalid,
            preview.unmapped
        ),
        (2, 1, 1, 5)
    );
    assert_eq!(
        preview.details,
        [
            "Songs[0].Style",
            "Songs[0].Verses[0].Duration",
            "Songs[1].Verses[0].Tag",
            "Songs[2].Key",
            "Songs[2].Verses[1].Tag",
        ]
    );
}

#[test]
fn import_diagnostics_keep_source_locations_and_fit_complete_callbacks() {
    use crate::wire::{LIMIT, callback_script};
    let fixture = Fixture::new();
    let library = Library::new(fixture.db());
    let large_part = "\u{1}".repeat(limits::TEXT_BYTES);
    let mut rows = vec![json!({"Text":"Skipped","Verses":[]})];
    rows.extend((1..=25).map(|id| {
        let body = if id == 25 {
            large_part.as_str()
        } else {
            "Safe definition"
        };
        json!({
            "ID":id,"Text":format!("{id:02} {}", "'\\".repeat(78)), "Sequence":"PRIVATE_TOKEN",
            "Capo":-2, "Verses":[{"Text":body}]
        })
    }));
    let source = fixture_book(rows);
    let first = library.stage(&source).unwrap();
    let token = first.token.parse().unwrap();
    let mut offset = first.next_offset;
    let mut covered = first.items.len();
    assert_eq!(covered, 12);
    assert_eq!(first.previous_offset, None);
    assert_eq!(
        first.items[0].review.as_ref().unwrap().field,
        "Songs[1].Sequence"
    );
    assert_eq!(first.items[0].source_index, 1);
    assert_eq!(first.details[0], "Songs[1].Capo");
    assert!(callback_script(&first).len() <= LIMIT);
    while let Some(next) = offset {
        let pending = library.pending.lock().unwrap();
        let page = library.import_preview(&pending, token, next).unwrap();
        assert_eq!(page.previous_offset, Some(next - 12));
        assert_eq!(
            (page.ready, page.review, page.invalid, page.unmapped),
            (0, 25, 1, 25)
        );
        assert_eq!(page.details.len(), 12);
        for item in &page.items {
            assert_eq!(item.index as usize, covered);
            assert_eq!(item.source_index, item.index + 1);
            let review = item.review.as_ref().unwrap();
            assert_eq!(review.reason, "orderToken");
            assert_eq!(
                review.field,
                format!("Songs[{}].Sequence", item.source_index)
            );
            covered += 1;
        }
        let callback = callback_script(&page);
        assert!(callback.len() <= LIMIT);
        assert!(!callback.contains("PRIVATE_TOKEN"));
        offset = page.next_offset;
    }
    assert_eq!(covered, 25);
    let incoming = library.inspect_incoming(token, 24).unwrap();
    assert_eq!(incoming.parts, [large_part.as_str()]);
    assert_eq!(
        incoming.review.as_ref().unwrap().field,
        "Songs[25].Sequence"
    );
    assert!(incoming.existing_id.is_none());
    let callback = callback_script(&incoming);
    assert!(callback.len() <= LIMIT && !callback.contains("PRIVATE_TOKEN"));
    assert!(!fixture.db().exists());
    assert!(library.inspect_incoming(token, 25).is_err());
    let summary = library.finish(token, Some(true)).unwrap().unwrap();
    assert_eq!(
        (
            summary.invalid,
            summary.retained_for_review,
            summary.unmapped
        ),
        (1, 25, 25)
    );
    assert!(library.inspect_incoming(token, 24).is_err());
    drop(library);

    let before = std::fs::read(fixture.db()).unwrap();
    let library = Library::new(fixture.db());
    let again = library.stage(&source).unwrap();
    let token = again.token.parse().unwrap();
    let incoming = library.inspect_incoming(token, 24).unwrap();
    assert_eq!(incoming.existing_id.as_deref(), Some("25"));
    assert!(incoming.existing_review);
    assert!(library.finish(token, None).unwrap().is_none());
    assert_eq!(std::fs::read(fixture.db()).unwrap(), before);
    library
        .with_db(|db| {
            let (parts, review) = store::inspection(db, 25, false)?;
            assert_eq!(parts, [large_part.as_str()]);
            assert_eq!(
                (review.reason.as_str(), review.field.as_str()),
                ("orderToken", "Sequence")
            );
            let inspected = crate::wire::checked(SongInspection { parts, review })?;
            assert!(callback_script(&inspected).len() <= LIMIT);
            Ok(())
        })
        .unwrap();
}

#[test]
fn vp9_optional_music_respects_source_and_canonical_metadata_budgets() {
    let fixture = Fixture::new();
    let library = Library::new(fixture.db());
    let mut budget = limits::METADATA_BYTES
        - ("Book".len() + "Canonical A".len() + "draft-1".len() + "videopsalm".len())
        - 2;
    let mut verses = Vec::new();
    while budget > 0 {
        let local = format!("s{}", verses.len() + 1);
        budget -= local.len() + "lyrics".len();
        let source_len = budget.min(512);
        budget -= source_len;
        verses.push(json!({"ID":"x".repeat(source_len),"Text":"A"}));
    }
    let source_metadata_base = "Book".len() + "Source".len() + 1; // One source ID.
    let reference = format!(
        "C{}",
        " ".repeat(limits::METADATA_BYTES - source_metadata_base - 3 - 1)
    );
    let source_limited = json!({
        "Text":"Source","Key":"Cm","Capo":24,"VerseOrder":[reference],
        "Verses":[{"ID":"C","Text":"B"}]
    });
    let source = fixture_book(vec![
        json!({"Text":"Canonical A","Key":"Cm","Verses":verses}),
        json!({"Text":"Canonical B","Key":"C#m","Capo":0,"Verses":verses}),
        source_limited,
    ]);
    let preview = library.stage(&source).unwrap();
    assert_eq!((preview.ready, preview.review, preview.invalid), (3, 0, 0));
    assert_eq!(preview.details, ["Songs[1].Key", "Songs[2].Capo"]);
    assert_eq!(preview.unmapped, 2);
    library
        .finish(preview.token.parse().unwrap(), Some(false))
        .unwrap();
    library
        .with_db(|db| {
            assert_eq!(read_payload(db, 1)["music"], json!({"key":"Cm"}));
            assert_eq!(read_payload(db, 2)["music"], json!({"capo":0}));
            assert_eq!(read_payload(db, 3)["music"], json!({"key":"Cm"}));
            assert_eq!(stored_song(db, 3)?.verses, ["B"]);
            Ok(())
        })
        .unwrap();
}

#[test]
fn canonical_order_metadata_limit_retains_safe_originals_even_without_music() {
    let fixture = Fixture::new();
    let library = Library::new(fixture.db());
    let mut verses = vec![json!({"ID":1,"Text":"Unused definition"}); limits::SLIDES - 1];
    verses.push(json!({"ID":0,"Tag":1,"Text":"Repeat marker"}));
    let row = |title: &str, count: usize| {
        json!({
            "Text":title,
            "Sequence":vec!["C"; count].join(" "),
            "Copyright":"x".repeat(4096),
            "Verses":verses,
        })
    };
    // Equal title lengths keep 502 references at exactly 64 KiB in draft-1.
    let ready = row("Fit A", 502);
    let mut held = vec![row("Rev B", 503), row("Rev C", 512), row("Rev D", 513)];
    for (title, field) in [("Rev E", "VerseOrder"), ("Rev F", "VerseSequence")] {
        let mut alternative = row(title, 0);
        alternative.as_object_mut().unwrap().remove("Sequence");
        alternative[field] = json!(vec![0; 503]);
        held.push(alternative);
    }
    let mut unsafe_definitions = row("Bad G", 513);
    unsafe_definitions["Copyright"] = json!("£".repeat(4096));
    let mut unsafe_unordered = unsafe_definitions.clone();
    unsafe_unordered["Text"] = json!("Bad H");
    unsafe_unordered.as_object_mut().unwrap().remove("Sequence");
    let source = fixture_book(
        [ready]
            .into_iter()
            .chain(held.iter().cloned())
            .chain([unsafe_definitions, unsafe_unordered])
            .collect(),
    );
    let preview = library.stage(&source).unwrap();
    assert_eq!((preview.ready, preview.review, preview.invalid), (1, 5, 2));
    assert_eq!(preview.unmapped, 2); // Tags without a supported Sequence.
    assert!(preview.items[0].review.is_none());
    for (item, field) in preview.items[1..].iter().zip([
        "Sequence",
        "Sequence",
        "Sequence",
        "VerseOrder",
        "VerseSequence",
    ]) {
        let review = item.review.as_ref().unwrap();
        assert_eq!(
            review.field,
            format!("Songs[{}].{field}", item.source_index)
        );
        assert_eq!(review.reason, "orderLimit");
    }
    let summary = library
        .finish(preview.token.parse().unwrap(), Some(true))
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            summary.imported,
            summary.retained_for_review,
            summary.invalid
        ),
        (1, 5, 2)
    );
    drop(library);

    Library::new(fixture.db())
        .with_db(|db| {
            assert_eq!(stored_song(db, 1)?.verses.len(), 502);
            for (index, row) in held.iter().enumerate() {
                let id = (index + 2) as i64;
                let mut original = Vec::new();
                export::original(db, id, false, &mut original)?;
                assert_eq!(original, row.to_string().as_bytes());
                assert!(stored_song(db, id).is_err());
            }
            let hits = search(db, "Unused definition", 0)?.songs;
            assert_eq!(hits.len(), 6);
            for review in hits.iter().filter_map(|hit| hit.review.as_ref()) {
                assert_eq!(
                    (review.state.as_str(), review.reason.as_str()),
                    ("order_review", "orderLimit")
                );
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn m1_migration_keeps_identity_and_separates_review_and_corrected_copy() {
    let fixture = Fixture::new();
    fixture.mixed_v1();
    Connection::open(fixture.db())
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER keep_v1_rows BEFORE UPDATE ON songs
         BEGIN SELECT RAISE(ABORT, 'v1 row rewritten'); END;",
        )
        .unwrap();
    let library = Library::new(fixture.db());
    library
        .with_db(|db| {
            assert_eq!(store::version(db).unwrap(), 2);
            let payload = read_payload(db, 4);
            let original: String = db
                .query_row("SELECT verses FROM songs WHERE id=4", [], |row| row.get(0))
                .unwrap();
            assert_eq!(original, r#"["Żółć","Żółć"]"#);
            assert_eq!(payload["sections"][0]["slides"][0], "Żółć");
            assert_eq!(payload["sections"][1]["slides"][0], "Żółć");
            assert_ne!(payload["sections"][0]["id"], payload["sections"][1]["id"]);
            assert!(payload["sections"][0].get("sourceId").is_none());
            assert_eq!(payload["credits"][0]["role"], "unspecified");
            assert_eq!(payload["credits"][1]["role"], "music");
            assert_eq!(payload["copyright"], "Rights");
            assert_eq!(payload["origin"]["number"], "4");
            assert_eq!(search(db, "zolc", 0)?.songs[0].id, "4");
            let flag = search_rows(db, "Reviewable", 0, None, true, true)?
                .songs
                .remove(0);
            assert_eq!(flag.id, "8");
            assert!(flag.title_excerpt);
            assert_eq!(flag.review.unwrap().reason, "invalidTitle");
            assert!(stored_song(db, 8).is_err());
            assert_eq!(store::inspection(db, 8, false)?.0, ["Reviewable"]);
            let mut original = Vec::new();
            export::original(db, 8, false, &mut original)?;
            let original: Json = serde_json::from_slice(&original).unwrap();
            assert_eq!(original["fields"]["title"]["bytes"], "78".repeat(161));
            let new_id = store::copy_review(db, 8, "Corrected", &[1])?;
            assert_ne!(new_id, 8);
            assert_eq!(read_payload(db, new_id)["origin"]["format"], "personal");
            assert_eq!(stored_song(db, new_id)?.verses, ["Reviewable"]);
            assert!(stored_song(db, 8).is_err());
            Ok(())
        })
        .unwrap();
    drop(library);
    Library::new(fixture.db())
        .with_db(|db| {
            assert_eq!(store::version(db).unwrap(), 2);
            assert_eq!(stored_song(db, 4)?.verses, ["Żółć", "Żółć"]);
            assert_eq!(stored_song(db, 11)?.verses, ["Line"]);
            assert_eq!(search_rows(db, "", 0, None, true, true)?.songs.len(), 1);
            Ok(())
        })
        .unwrap();
}

#[test]
fn opening_an_early_v2_database_keeps_payloads_and_review_originals() {
    let fixture = Fixture::new();
    fixture.mixed_v1();
    let db = Connection::open(fixture.db()).unwrap();
    db.execute_batch(
        "ALTER TABLE songs ADD COLUMN state TEXT NOT NULL DEFAULT 'legacy_review';
         ALTER TABLE songs ADD COLUMN payload TEXT;
         ALTER TABLE songs ADD COLUMN revision INTEGER;
         ALTER TABLE songs ADD COLUMN choice TEXT;
         ALTER TABLE songs ADD COLUMN reason TEXT;
         ALTER TABLE songs ADD COLUMN field TEXT;
         ALTER TABLE songs ADD COLUMN source_fragment TEXT;
         PRAGMA user_version=2;",
    )
    .unwrap();
    let row = import::Song::flat("Stable", vec!["Żółć".into(), "Żółć".into()]);
    let canonical = adapt::canonical("Book", &row, OriginFormat::Legacy).unwrap();
    let payload = serde_json::to_string(canonical.payload()).unwrap();
    db.execute(
        "UPDATE songs SET state='ready',payload=?,revision=7 WHERE id=4",
        [&payload],
    )
    .unwrap();
    db.execute(
        "UPDATE songs SET reason='invalidTitle',field='$.title' WHERE id=8",
        [],
    )
    .unwrap();
    db.execute(
        "UPDATE songs SET state='order_review',reason='orderUnresolved',field='VerseOrder',source_fragment=? WHERE id=11",
        [r#"{Text:"Other",VerseOrder:"ghost"}"#],
    ).unwrap();
    drop(db);

    Library::new(fixture.db())
        .with_db(|db| {
            assert_eq!(store::version(db).unwrap(), 2);
            assert_eq!(stored_song(db, 4)?.verses, ["Żółć", "Żółć"]);
            assert_eq!(
                db.query_row("SELECT revision FROM song_data WHERE id=4", [], |row| row
                    .get::<_, i64>(
                    0
                ))
                .unwrap(),
                7
            );
            assert_eq!(search(db, "original index", 0)?.songs.len(), 3);
            assert_eq!(store::inspection(db, 8, false)?.1.reason, "invalidTitle");
            let mut original = Vec::new();
            export::original(db, 11, false, &mut original)?;
            assert_eq!(original, br#"{Text:"Other",VerseOrder:"ghost"}"#);
            Ok(())
        })
        .unwrap();
}

#[test]
fn m2_index_failure_rolls_back_latches_read_only_and_allows_explicit_retry() {
    let fixture = Fixture::new();
    fixture.mixed_v1();
    store::INDEX_FAILURE.with(|counter| counter.set(Some(1)));
    let library = Library::new(fixture.db());
    assert_eq!(
        library.with_db(|_| Ok(())).err().as_deref(),
        Some("library-read-only")
    );
    for _ in 0..2 {
        library
            .access(|state| {
                let OpenLibrary::Recovery {
                    db: Some(db),
                    notice,
                } = state
                else {
                    panic!("Expected latched recovery");
                };
                assert!(notice.readable);
                assert!(notice.detail.contains("disk is full"));
                assert_eq!(store::version(db).unwrap(), 1);
                assert!(db.prepare("SELECT payload FROM song_data").is_err());
                assert_eq!(
                    search_rows(db, "original index", 0, Some(notice), true, true)?
                        .songs
                        .len(),
                    3
                );
                assert_eq!(store::inspection(db, 4, true)?.0, ["Żółć", "Żółć"]);
                let mut original = Vec::new();
                export::original(db, 4, true, &mut original)?;
                assert_eq!(
                    serde_json::from_slice::<Json>(&original).unwrap()["id"],
                    "4"
                );
                assert!(db.execute("DELETE FROM songs", []).is_err());
                Ok(())
            })
            .unwrap();
    }
    let backup_path = fixture.0.join("backup.sqlite");
    library
        .access(|state| {
            let OpenLibrary::Recovery { db: Some(db), .. } = state else {
                panic!("Expected readable recovery");
            };
            export::backup(db, &backup_path)
        })
        .unwrap();
    let backup = readonly_copy(&backup_path);
    assert_eq!(store::version(&backup).unwrap(), 1);
    assert_eq!(
        search_rows(
            &backup,
            "original",
            0,
            Some(&LibraryRecovery {
                path: String::new(),
                detail: String::new(),
                readable: true,
            }),
            true,
            true
        )
        .unwrap()
        .songs
        .len(),
        3
    );
    library.retry().unwrap();
    library
        .with_db(|db| {
            assert_eq!(store::version(db).unwrap(), 2);
            assert_eq!(search(db, "zolc", 0)?.songs[0].id, "4");
            Ok(())
        })
        .unwrap();
}

#[test]
fn corrupt_library_reports_its_path_and_is_not_recreated() {
    let fixture = Fixture::new();
    let original = b"Unrecognizable SQLite file";
    std::fs::write(fixture.db(), original).unwrap();
    let library = Library::new(fixture.db());
    library
        .access(|state| {
            let OpenLibrary::Recovery { db: None, notice } = state else {
                panic!("Expected unreadable database");
            };
            assert_eq!(notice.path, fixture.db().display().to_string());
            assert!(!notice.readable);
            assert!(!notice.detail.is_empty());
            for id in [None, Some(1)] {
                let path = fixture.0.join("unreadable");
                assert!(export::write(state, id, &path).is_err());
                assert!(!path.exists());
            }
            Ok(())
        })
        .unwrap();
    library.retry().unwrap();
    assert_eq!(std::fs::read(fixture.db()).unwrap(), original);
}

fn readonly_copy(path: &std::path::Path) -> Connection {
    let copy = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert_eq!(
        copy.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    copy
}

#[test]
fn normal_backup_preserves_rows_and_index() {
    let fixture = Fixture::new();
    fixture.mixed_v1();
    Library::new(fixture.db())
        .with_db(|db| {
            assert!(export::original(db, 4, false, &mut Vec::new()).is_err());
            let path = fixture.0.join("copy.sqlite");
            export::backup(db, &path)?;
            let copy = readonly_copy(&path);
            assert_eq!(store::version(&copy).unwrap(), 2);
            for id in [4, 11] {
                assert_eq!(read_payload(db, id), read_payload(&copy, id));
            }
            assert_eq!(
                json!(search(db, "zolc", 0)?),
                json!(search(&copy, "zolc", 0)?)
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn v1_recovery_searches_polish_titles_when_fts_is_unavailable() {
    let fixture = Fixture::new();
    let db = Connection::open(fixture.db()).unwrap();
    store::initialize_v1(&db).unwrap();
    legacy(&db, 9, "Łaska i żółć", r#"["Definition"]"#);
    db.execute("DROP TABLE song_search", []).unwrap();
    drop(db);
    let library = Library::new(fixture.db());
    library
        .access(|state| {
            let OpenLibrary::Recovery {
                db: Some(db),
                notice,
            } = state
            else {
                panic!("Expected readable recovery");
            };
            assert!(search_rows(db, "laska", 0, Some(notice), true, true).is_err());
            let path = fixture.0.join("copy.sqlite");
            export::backup(db, &path)?;
            let copy = readonly_copy(&path);
            store::register_recovery_fold(&copy).unwrap();
            for source in [&*db, &copy] {
                assert_eq!(store::version(source).unwrap(), 1);
                assert!(source.prepare("SELECT * FROM song_search").is_err());
                assert_eq!(store::inspection(source, 9, true)?.0, ["Definition"]);
                assert!(source.execute("DELETE FROM songs", []).is_err());
            }
            for query in ["Łaska", "laska", "ŻÓŁĆ", "zolc", "9"] {
                let page = search_rows(db, query, 0, Some(notice), true, false)?;
                assert_eq!(
                    json!(page),
                    json!(search_rows(&copy, query, 0, Some(notice), true, false)?)
                );
                assert_eq!(page.songs.len(), 1, "{query}");
                assert_eq!(page.songs[0].id, "9");
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn invalid_utf8_in_a_legacy_row_keeps_other_records_visible() {
    let fixture = Fixture::new();
    fixture.mixed_v1();
    let db = Connection::open(fixture.db()).unwrap();
    db.execute(
        "UPDATE songs SET title=CAST(x'ff00' AS TEXT) WHERE id=8",
        [],
    )
    .unwrap();
    drop(db);
    Library::new(fixture.db())
        .with_db(|db| {
            let page = search(db, "", 0)?;
            assert_eq!(page.songs.len(), 3);
            let row = page.songs.iter().find(|row| row.id == "8").unwrap();
            assert!(row.title_excerpt);
            assert_eq!(row.review.as_ref().unwrap().reason, "invalidTitle");
            let mut bytes = Vec::new();
            export::original(db, 8, false, &mut bytes)?;
            let row = serde_json::from_slice::<Json>(&bytes).unwrap();
            let fields = row["fields"].as_object().unwrap();
            assert_eq!(fields.len(), 9);
            for (name, field) in fields {
                let hex = field["bytes"].as_str().unwrap();
                let decoded: Vec<_> = (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                    .collect();
                let (kind, raw): (String, Vec<u8>) = db
                    .query_row(
                        &format!(
                            "SELECT typeof({name}),CAST({name} AS BLOB) FROM songs WHERE id=8"
                        ),
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .unwrap();
                assert_eq!(field["type"], kind);
                assert_eq!(decoded, raw);
            }
            assert_eq!(
                serde_json::from_slice::<Json>(&bytes).unwrap()["fields"]["title"]["bytes"],
                "ff00"
            );
            Ok(())
        })
        .unwrap();
}

fn fixture_book(songs: Vec<Json>) -> String {
    json!({"Text": "Book", "Songs": songs}).to_string()
}

#[test]
fn identical_numeric_sources_do_not_duplicate_migrated_records() {
    let fixture = Fixture::new();
    let db = Connection::open(fixture.db()).unwrap();
    store::initialize_v1(&db).unwrap();
    // These are the persisted keys and numbers produced by the v1 adapter.
    for (id, number) in [(1, "42"), (2, "1.0"), (3, "1.8446744073709552e+19")] {
        db.execute(
            "INSERT INTO songs VALUES (?1,'Book','number:'||?2,?3,?2,'','','','','[\"Original\"]')",
            params![id, number, format!("Fixture {id}")],
        )
        .unwrap();
    }
    db.execute(
        "INSERT INTO songs VALUES (6,'Book','number:2.0','','2.0','','','','','[\"Original\"]')",
        [],
    )
    .unwrap();
    drop(db);
    let library = Library::new(fixture.db());
    library.with_db(|db| {
        for (number, title, id) in [("42", "Fixture 1", 1), ("1e0", "Fixture 2", 2), ("1.00", "Fixture 2", 2),
            ("18446744073709551616", "Fixture 3", 3), ("18446744073709551617", "Different source", 3)] {
            let source = format!(r#"{{"Text":"Book","Songs":[{{"Text":"{title}","ID":{number},"Verses":[{{"Text":"Original"}}]}}]}}"#);
            let batch = import::parse(&source)?;
            let ambiguous = id != 1;
            assert_eq!(store::source_match(db, "Book", &batch.songs[0]).unwrap(), Some((id, false, ambiguous)));
            let summary = commit_import(db, &batch, true)?;
            assert_eq!(summary.imported, 0, "{number}");
            assert_eq!(summary.identity_conflicts, u32::from(ambiguous));
        }
            assert_eq!(search(db, "", 0)?.songs.len(), 4);
            assert_eq!(stored_song(db, 3)?.verses, ["Original"]);
            let held = r#"{"Text":"Book","Songs":[{"Text":"Corrected","ID":2e0,"Verses":[{"Text":"Original"}]}]}"#;
            let batch = import::parse(held)?;
            assert_eq!(store::source_match(db, "Book", &batch.songs[0]).unwrap(), Some((6, true, true)));
            assert_eq!(commit_import(db, &batch, true)?.identity_conflicts, 1);
        let fresh = r#"{"Text":"Fresh","Songs":[
            {"Text":"One","ID":1.0,"Verses":[{"Text":"First"}]},
            {"Text":"Two","ID":1e0,"Verses":[{"Text":"Second"}]}
        ]}"#;
        assert_eq!(import_source(db, fresh)?.imported, 2);
            let id = search(db, "Second", 0)?.songs[0].id.parse().unwrap();
            assert_eq!(read_payload(db, id)["origin"]["number"], "1e0");
        assert_eq!(import_source(db, fresh)?.duplicates, 2);
        Ok(())
    }).unwrap();
    let staged = library.stage(r#"{"Text":"Book","Songs":[{"Text":"Fixture 2","ID":1e0,"Verses":[{"Text":"Original"}]}]}"#).unwrap();
    assert!(staged.items[0].identity_conflict);
    let summary = library
        .finish(staged.token.parse().unwrap(), Some(true))
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            summary.imported,
            summary.retained_for_review,
            summary.identity_conflicts
        ),
        (0, 0, 1)
    );
}

#[test]
fn m3_mixed_staging_cancels_without_writes_and_never_replaces_any_source() {
    let fixture = Fixture::new();
    fixture.mixed_v1();
    let library = Library::new(fixture.db());
    let ready = json!({"Text":"Ready","ID":6,"Verses":[{"Text":"Playable"}]});
    let held = json!({"Text":"Held","ID":7,"VerseOrder":vec!["C";512],"Verses":[{"ID":"C","Text":"x".repeat(257)}]});
    let source = fixture_book(vec![ready.clone(), held.clone()]);
    {
        let empty = Fixture::new();
        let library = Library::new(empty.db());
        let staged = library.stage(&source).unwrap();
        let recovered = library.pending_preview().unwrap().unwrap();
        assert_eq!(recovered.token, staged.token);
        assert_eq!((recovered.ready, recovered.review), (1, 1));
        assert!(
            library
                .finish(recovered.token.parse().unwrap(), None)
                .unwrap()
                .is_none()
        );
        assert!(library.pending_preview().unwrap().is_none());
        assert!(!empty.db().exists());
    }
    library
        .with_db(|db| {
            assert_eq!(store::version(db).unwrap(), 2);
            Ok(())
        })
        .unwrap();
    let before = std::fs::read(fixture.db()).unwrap();
    let preview = library.stage(&source).unwrap();
    assert_eq!((preview.ready, preview.review), (1, 1));
    assert_eq!(
        preview.items[1].review.as_ref().unwrap().reason,
        "orderLimit"
    );
    assert_eq!(
        preview.items[1].review.as_ref().unwrap().field,
        "Songs[1].VerseOrder"
    );
    let token = preview.token.parse().unwrap();
    assert!(library.finish(token, None).unwrap().is_none());
    assert_eq!(std::fs::read(fixture.db()).unwrap(), before);
    assert!(library.finish(token, Some(true)).is_err());
    let preview = library.stage(&source).unwrap();
    assert!(library.stage(&source).is_err());
    store::INDEX_FAILURE.with(|counter| counter.set(Some(1)));
    assert!(
        library
            .finish(preview.token.parse().unwrap(), Some(true))
            .is_err()
    );
    library
        .with_db(|db| {
            assert_eq!(search(db, "", 0)?.songs.len(), 3);
            assert_eq!(
                db.query_row("SELECT count(*) FROM song_search", [], |row| row
                    .get::<_, u32>(0))
                    .unwrap(),
                3
            );
            Ok(())
        })
        .unwrap();
    let summary = library
        .finish(preview.token.parse().unwrap(), Some(true))
        .unwrap()
        .unwrap();
    assert_eq!((summary.imported, summary.retained_for_review), (1, 1));
    library
        .with_db(|db| {
            let held_id = search_rows(db, "Held", 0, None, true, true)?.songs[0]
                .id
                .parse()
                .unwrap();
            assert!(stored_song(db, held_id).is_err());
            let mut bytes = Vec::new();
            export::original(db, held_id, false, &mut bytes)?;
            assert_eq!(serde_json::from_slice::<Json>(&bytes).unwrap(), held);
            assert_eq!(
                serde_json::from_slice::<Json>(&bytes).unwrap()["VerseOrder"]
                    .as_array()
                    .unwrap()
                    .len(),
                512
            );

            assert_eq!(import_source(db, &source)?.duplicates, 2);
            let mut collision = held.clone();
            collision["ID"] = json!(6);
            assert_eq!(
                import_source(db, &fixture_book(vec![collision]))?.duplicates,
                1
            );
            let ready_id = search(db, "Ready", 0)?.songs[0].id.parse().unwrap();
            assert_eq!(stored_song(db, ready_id)?.verses, ["Playable"]);
            let mut replacement = ready.clone();
            replacement["ID"] = json!(7);
            assert_eq!(
                import_source(db, &fixture_book(vec![replacement]))?.duplicates,
                1
            );
            assert!(stored_song(db, held_id).is_err());
            Ok(())
        })
        .unwrap();
}

#[test]
fn adapter_reports_unknown_fields_and_preserves_known_ids_and_whitespace() {
    let fixture = Fixture::new();
    let library = Library::new(fixture.db());
    let source = fixture_book(vec![json!({
        "Text": "Fixture", "Guid": " opaque ID ", "Theme": "Ignored",
        "VerseSequence": ["V"], "Verses": [
            {"ID": " V ", "Text": "  Line\r\nNext  ", "Layout": "Unknown"}
        ],
    })]);
    let preview = library.stage(&source).unwrap();
    assert_eq!(preview.unmapped, 2);
    assert!(
        preview
            .details
            .iter()
            .any(|field| field.ends_with(".Layout"))
    );
    assert!(
        preview
            .details
            .iter()
            .any(|field| field.ends_with(".Theme"))
    );
    assert_eq!(
        library
            .finish(preview.token.parse().unwrap(), Some(false))
            .unwrap()
            .unwrap()
            .imported,
        1
    );
    library
        .with_db(|db| {
            let payload = read_payload(db, 1);
            assert_eq!(payload["origin"]["songId"], " opaque ID ");
            assert_eq!(payload["sections"][0]["sourceId"], " V ");
            assert_eq!(stored_song(db, 1)?.verses, ["  Line\nNext  "]);
            Ok(())
        })
        .unwrap();
}

#[test]
fn explicit_null_or_unknown_alternative_is_never_playable_source_order() {
    let fixture = Fixture::new();
    let library = Library::new(fixture.db());
    let source = fixture_book(vec![
        json!({"Text":"Missing order","VerseOrder":null,"Verses":[{"Text":"Lyrics"}]}),
        json!({"Text":"Foreign orders","Arrangements":[["C"]],"Verses":[{"ID":"C","Text":"Lyrics"}]}),
    ]);
    let plan = library.stage(&source).unwrap();
    assert_eq!((plan.ready, plan.review), (0, 2));
    assert_eq!(
        plan.items[0].review.as_ref().unwrap().reason,
        "orderInvalid"
    );
    let review = plan.items[1].review.as_ref().unwrap();
    assert_eq!(
        (review.reason.as_str(), review.field.as_str()),
        ("orderUnsupported", "Songs[1].Arrangements")
    );
    let summary = library
        .finish(plan.token.parse().unwrap(), Some(true))
        .unwrap()
        .unwrap();
    assert_eq!(summary.retained_for_review, 2);
}

#[test]
fn m4_alternate_order_is_never_used_for_a_held_song_after_reindexing() {
    let fixture = Fixture::new();
    fixture.mixed_v1();
    Connection::open(fixture.db())
        .unwrap()
        .execute(
            "UPDATE songs SET verses=? WHERE id=4",
            [r#"["Other search text"]"#],
        )
        .unwrap();
    let library = Library::new(fixture.db());
    let source = r#"{Text:"Book",Songs:[{ID:33,Text:"Held",VerseOrder:"ghost",VerseSequence:["C"],Verses:[{ID:"C",Text:"First"},{ID:"V",Text:"Żółć"}]}]}"#;
    let original = source
        .split_once("Songs:[")
        .unwrap()
        .1
        .strip_suffix("]}")
        .unwrap();
    let token = library.stage(source).unwrap().token.parse().unwrap();
    assert_eq!(
        library
            .finish(token, Some(true))
            .unwrap()
            .unwrap()
            .retained_for_review,
        1
    );
    drop(library);
    Library::new(fixture.db())
        .with_db(|db| {
            store::rebuild(db).map_err(|error| error.to_string())?;
            let page = search(db, "zolc", 0)?;
            assert_eq!(page.songs.len(), 1);
            let hit = &page.songs[0];
            let reason = hit.review.as_ref().unwrap();
            assert_eq!(
                (&*reason.state, &*reason.field),
                ("order_review", "VerseOrder")
            );
            let id = hit.id.parse().unwrap();
            assert!(stored_song(db, id).is_err());
            let mut session = crate::presentation::Session::default();
            session
                .apply(crate::contracts::PresentationAction::SetBlackout { enabled: true })
                .unwrap();
            let before = serde_json::to_value(session.bootstrap()).unwrap();
            let request = session.begin_library_play();
            let direct = stored_song(db, id).and_then(|song| {
                session
                    .play_library(request, id.to_string(), song, 0)
                    .map_err(str::to_owned)
            });
            assert!(direct.is_err());
            assert_eq!(serde_json::to_value(session.bootstrap()).unwrap(), before);
            let mut fragment = Vec::new();
            export::original(db, id, false, &mut fragment)?;
            assert_eq!(fragment, original.as_bytes());
            assert_eq!(store::inspection(db, id, false)?.0, ["First", "Żółć"]);
            let copy = store::copy_review(db, id, "Selected order", &[2, 1, 1])?;
            assert_eq!(stored_song(db, copy)?.verses, ["Żółć", "First", "First"]);
            assert!(stored_song(db, id).is_err());
            Ok(())
        })
        .unwrap();
}
