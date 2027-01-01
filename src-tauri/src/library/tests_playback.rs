use super::*;
use crate::{
    contracts::{
        LiveOrigin, OutputStatus, PresentationAction as Action, PreviewState, PreviewTarget,
    },
    presentation::Session,
};

const ORDERS: &str = include_str!(
    "../../../openspec/changes/archive/2027-01-01-establish-canonical-song-model/contract/examples/orders.json"
);
const VARIANTS: &str = include_str!(
    "../../../openspec/changes/archive/2027-01-01-establish-canonical-song-model/contract/examples/variants.json"
);
const SPLIT: &str = include_str!(
    "../../../openspec/changes/archive/2027-01-01-establish-canonical-song-model/contract/examples/split.json"
);

fn library(draft: &str) -> Connection {
    let db = Connection::open_in_memory().unwrap();
    initialize(&db).unwrap();
    let song = psalmopen::song::Song::parse(draft).unwrap();
    db.execute(
        "INSERT INTO songs VALUES (1,'Book','source',?,'','','','','','[]')",
        [&song.payload().title],
    )
    .unwrap();
    SongData::Ready(draft.into()).insert(&db, 1).unwrap();
    db
}

fn open(session: &mut Session, db: &Connection, index: u32) -> PreviewState {
    let request = session.begin_preview();
    session
        .select_preview(
            request,
            PreviewTarget::Library {
                song_id: "1".into(),
                index,
            },
            Some(stored_song(db, 1).unwrap()),
        )
        .unwrap()
        .unwrap()
}

fn bound_play(preview: &PreviewState, index: u32) -> Action {
    Action::LibraryPart {
        snapshot: preview.library.as_ref().unwrap().snapshot.clone(),
        index,
    }
}

fn fresh(session: &mut Session, db: &Connection) -> bool {
    let request = session.begin_library_play();
    session
        .play_library(request, "1".into(), stored_song(db, 1).unwrap(), 0)
        .unwrap()
}

#[test]
fn held_parts_require_explicit_snapshot_acceptance_and_keep_the_original() {
    let mut db = Connection::open_in_memory().unwrap();
    initialize(&db).unwrap();
    let held = r#"{Text:"Held",Sequence:"V1 V2 V3 V4",Verses:[{Text:"<s846>A</s>"},{ID:2,Text:"<i>B</i>"},{ID:3,Text:"C"}]}"#;
    let ready = r#"{Text:"Ready",Verses:[{Text:"<s769>A</s> / x 2"}]}"#;
    import_source(
        &mut db,
        &format!(r#"{{Text:"Book",Songs:[{held},{ready}]}}"#),
    )
    .unwrap();
    assert_eq!(stored_song(&db, 2).unwrap().verses, ["A / x 2"]);
    assert!(review_parts(&db, 2).is_err());
    let mut session = Session::default();
    let before = session.audience();
    let request = session.begin_preview();
    let previous = session
        .select_preview(
            request,
            PreviewTarget::Library {
                song_id: "2".into(),
                index: 0,
            },
            Some(stored_song(&db, 2).unwrap()),
        )
        .unwrap()
        .unwrap();
    let request = session.begin_preview();
    let first = session
        .review_preview(request, "1".into(), review_parts(&db, 1).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(first.missing_marker, Some(4));
    assert_eq!(first.slide_count, 3);
    assert_eq!(session.preview_frame().slide.text, "A");
    assert!(first.library.is_none());
    assert!(session.enqueue_preview("1", &first.revision).is_err());
    assert!(session.apply(bound_play(&previous, 0)).is_err());
    assert!(
        session
            .apply(Action::PublishPreview {
                revision: first.revision.clone()
            })
            .is_err()
    );
    let request = session.begin_preview();
    let second = session
        .select_preview(
            request,
            PreviewTarget::ReviewPart {
                revision: first.revision.clone(),
                index: 1,
            },
            None,
        )
        .unwrap()
        .unwrap();
    assert_eq!(session.preview_frame().slide.text, "B");
    let request = session.begin_preview();
    assert!(
        session
            .select_preview(
                request,
                PreviewTarget::AcceptParts {
                    revision: first.revision
                },
                None
            )
            .is_err()
    );
    let request = session.begin_preview();
    let accepted = session
        .select_preview(
            request,
            PreviewTarget::AcceptParts {
                revision: second.revision,
            },
            None,
        )
        .unwrap()
        .unwrap();
    assert!(accepted.missing_marker.is_none());
    let token = &accepted.library.as_ref().unwrap().snapshot;
    let start = session.deck().len();
    assert!(session.enqueue_preview("2", token).is_err());
    let entry = session.enqueue_preview("1", token).unwrap();
    let queued = &session.deck()[start..];
    assert_eq!(
        queued
            .iter()
            .map(|slide| slide.text.as_str())
            .collect::<Vec<_>>(),
        ["A", "B", "C"]
    );
    assert!(
        queued
            .iter()
            .enumerate()
            .all(|(i, slide)| slide.entry == entry && slide.id == entry + i as u32)
    );
    assert_eq!(session.preview_frame().slide.text, "B");
    assert_eq!(session.preview_revision(), accepted.revision);
    assert_eq!(session.audience().revision, before.revision);
    assert_eq!(session.audience().slide.text, before.slide.text);
    assert_eq!(session.audience().blackout, before.blackout);
    assert!(
        session
            .apply(Action::PublishPreview {
                revision: accepted.revision
            })
            .unwrap()
    );
    assert_eq!(session.audience().slide.text, "B");
    assert!(session.apply(Action::Next).unwrap());
    assert_eq!(session.audience().slide.text, "C");
    let request = session.begin_preview();
    session
        .select_preview(request, PreviewTarget::Queue { slide_id: entry }, None)
        .unwrap();
    assert!(session.enqueue_preview("1", token).is_err());
    assert_eq!(session.deck().len(), start + 3);
    assert_eq!(session.preview_frame().slide.text, "A");
    assert_eq!(session.audience().slide.text, "C");
    assert!(stored_song(&db, 1).is_err());
    let mut original = Vec::new();
    export::original(&db, 1, false, &mut original).unwrap();
    assert_eq!(original, held.as_bytes());
}

#[test]
fn p1_clicked_repeat_and_selected_preview_publish_independently() {
    let db = library(ORDERS);
    let mut session = Session::default();
    let first = open(&mut session, &db, 0);
    let selection = session.begin_preview();
    let preview = session
        .select_preview(
            selection,
            PreviewTarget::LibraryPart {
                snapshot: first.library.unwrap().snapshot,
                index: 1,
            },
            None,
        )
        .unwrap()
        .unwrap();
    assert!(session.apply(bound_play(&preview, 3)).unwrap());
    assert_eq!(session.audience().slide.text, "Refren");
    assert!(!session.operator().can_next);
    assert!(
        matches!(session.operator().live_origin, LiveOrigin::Library { occurrence, .. } if occurrence.order_position == 3)
    );
    assert_eq!(session.preview_revision(), preview.revision);
    assert!(matches!(
        session.bootstrap().preview.target,
        Some(PreviewTarget::Library { index: 1, .. })
    ));
    assert!(
        session
            .apply(Action::PublishPreview {
                revision: preview.revision
            })
            .unwrap()
    );
    assert!(session.apply(Action::Next).unwrap());
    assert_eq!(session.audience().slide.text, "Druga");
}

#[test]
fn p2_old_preview_survives_revision_change_until_replaced() {
    let db = library(ORDERS);
    let mut session = Session::default();
    let old = open(&mut session, &db, 1);
    let changed = ORDERS.replace(
        "\"defaultArrangement\": \"long\"",
        "\"defaultArrangement\": \"short\"",
    );
    assert_ne!(changed, ORDERS);
    db.execute(
        "UPDATE song_data SET revision=2,payload=? WHERE id=1",
        [&changed],
    )
    .unwrap();
    assert!(
        session
            .apply(Action::PublishPreview {
                revision: old.revision.clone()
            })
            .unwrap()
    );
    assert_eq!(session.audience().slide.text, "Refren");
    let new = open(&mut session, &db, 1);
    assert_ne!(
        new.library.as_ref().unwrap().identity,
        old.library.as_ref().unwrap().identity
    );
    assert!(session.apply(bound_play(&new, 1)).unwrap());
    assert_eq!(session.audience().slide.text, "Żółć\nWiersz drugi");
    let before = serde_json::to_value(session.bootstrap()).unwrap();
    assert_eq!(session.apply(bound_play(&old, 1)), Err("Stale preview"));
    assert_eq!(
        session.apply(Action::PublishPreview {
            revision: old.revision
        }),
        Err("Stale preview")
    );
    assert_eq!(serde_json::to_value(session.bootstrap()).unwrap(), before);
    let pending = session.begin_publication();
    assert!(session.apply(Action::Stop).unwrap());
    let stopped = serde_json::to_value(session.bootstrap()).unwrap();
    assert_eq!(
        session.complete_publication(Some(pending), |session| {
            Ok(session.apply_accepted(bound_play(&new, 0))?)
        }),
        Ok(None)
    );
    assert_eq!(serde_json::to_value(session.bootstrap()).unwrap(), stopped);
}

#[test]
fn p3_variant_identity_and_authored_subslides_are_kept_in_live_origin() {
    let mut db = library(VARIANTS);
    let (playback, preparation) = store::playback_options(&db, 1).unwrap();
    assert!(playback.is_none());
    let preparation = preparation.unwrap();
    assert_eq!(preparation.choices.len(), 2);
    assert_eq!(
        stored_song(&db, 1).err().as_deref(),
        Some("arrangement-required")
    );
    assert!(store::prepare(&mut db, 1, "2", "pl").is_err());
    store::prepare(&mut db, 1, &preparation.revision, "pl").unwrap();
    let mut session = Session::default();
    let pl = open(&mut session, &db, 0);
    assert!(fresh(&mut session, &db));
    assert!(
        matches!(session.operator().live_origin, LiveOrigin::Library { identity, occurrence, .. }
        if identity == pl.library.unwrap().identity && occurrence.order_position == 1 && occurrence.slide_index == 0)
    );
    store::prepare(&mut db, 1, "1", "en").unwrap();
    assert!(fresh(&mut session, &db));
    assert_eq!(session.audience().slide.text, "One");
    assert!(
        matches!(session.operator().live_origin, LiveOrigin::Library { identity, occurrence, .. }
        if identity.arrangement.as_deref() == Some("en") && occurrence.order_position == 0)
    );
    let split = library(SPLIT);
    let mut split_session = Session::default();
    let preview = open(&mut split_session, &split, 0);
    split_session.apply(bound_play(&preview, 1)).unwrap();
    assert!(
        matches!(split_session.operator().live_origin, LiveOrigin::Library { occurrence, .. }
        if occurrence.order_position == 0 && occurrence.slide_index == 1)
    );
}

#[test]
fn p4_a_new_arrangement_changes_only_fresh_playback() {
    let mut db = library(ORDERS);
    let mut session = Session::default();
    let original = stored_song(&db, 1).unwrap();
    session.enqueue(&original.title, &original.verses).unwrap();
    let queue = session.bootstrap().queue_revision;
    let preview = open(&mut session, &db, 0);
    session
        .apply(Action::SetBlackout { enabled: true })
        .unwrap();
    session.set_output(OutputStatus::Active);
    assert!(fresh(&mut session, &db));
    assert!(session.acknowledge(&session.audience().revision));
    let before = serde_json::to_value(session.bootstrap()).unwrap();
    store::prepare(&mut db, 1, "1", "short").unwrap();
    assert_eq!(serde_json::to_value(session.bootstrap()).unwrap(), before);
    assert!(fresh(&mut session, &db));
    assert_eq!(session.audience().slide.text, "Refren");
    assert!(session.audience().blackout);
    assert!(!session.operator().confirmed);
    let page = session.slide_page(false, &queue, 0).unwrap().unwrap();
    assert_eq!(page.slides[3].id, 4);
    assert_eq!(page.slides[3].text, original.verses[0]);
    assert!(
        session
            .slide_page(true, &preview.revision, 0)
            .unwrap()
            .is_some()
    );
}

#[test]
fn p5_p6_stale_success_and_failure_do_not_commit_or_clear_newer_intents() {
    let db = library(ORDERS);
    for action in [
        Action::Publish { slide_id: 2 },
        Action::Draft {
            title: "Draft".into(),
            body: "New".into(),
            scripture: false,
            split_on_blank_lines: false,
            index: 0,
        },
        Action::PublishPreview {
            revision: "0".into(),
        },
        Action::Next,
        Action::Previous,
        Action::Stop,
    ] {
        let mut session = Session::default();
        let old = session.begin_publication();
        let new = session.begin_publication();
        session
            .complete_publication(Some(new), |s| Ok(s.apply_accepted(action)?))
            .unwrap();
        let before = serde_json::to_value(session.bootstrap()).unwrap();
        assert_eq!(
            session.complete_publication(Some(old), |s| Ok(s.play_library(
                old,
                "1".into(),
                stored_song(&db, 1)?,
                0
            )?)),
            Ok(None)
        );
        assert_eq!(
            session.complete_publication(Some(old), |_| Err("disk failure".into())),
            Ok(None)
        );
        assert_eq!(serde_json::to_value(session.bootstrap()).unwrap(), before);
        assert!(session.publication_is_current(new));
    }

    let mut session = Session::default();
    let old = session.begin_publication();
    let new = session.begin_publication();
    session
        .apply(Action::SetBlackout { enabled: true })
        .unwrap();
    assert_eq!(
        session.complete_publication(Some(old), |_| panic!("superseded failure was evaluated")),
        Ok(None)
    );
    assert_eq!(
        session.complete_publication(Some(new), |s| Ok(s.play_library(
            new,
            "1".into(),
            stored_song(&db, 1)?,
            0
        )?)),
        Ok(Some(true))
    );
    assert!(session.audience().blackout);
    assert_eq!(
        session.complete_publication(Some(old), |_| panic!("superseded success was evaluated")),
        Ok(None)
    );
}
