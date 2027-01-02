use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Slide {
    pub id: u32,
    pub entry: u32,
    pub name: String,
    pub omitted: bool,
    pub title: String,
    pub text: String,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum QueueEdit {
    Remove {
        entry: u32,
    },
    Move {
        id: u32,
        target: u32,
        whole: bool,
    },
    Repeat {
        id: u32,
    },
    Omit {
        id: u32,
    },
    Text {
        title: String,
        body: String,
        scripture: bool,
        #[serde(rename = "splitOnBlankLines")]
        split_on_blank_lines: bool,
    },
    Rehearsal,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Role {
    Preview,
    Live,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct CanvasSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Screen {
    pub key: String,
    pub number: u32,
    pub name: String,
    pub operator: bool,
    pub role: Option<Role>,
    pub confirmed: bool,
    pub canvas: Option<CanvasSize>,
    #[serde(rename = "acknowledgedRevision")]
    pub acknowledged_revision: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Routing {
    Identify {
        key: Option<String>,
    },
    Assign {
        key: String,
        role: Role,
        source: Option<String>,
    },
    Detach {
        key: Option<String>,
    },
    Preview {
        target: PreviewTarget,
    },
}

#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum PreviewTarget {
    Queue { slide_id: u32 },
    Library { song_id: String, index: u32 },
    LibraryPart { snapshot: String, index: u32 },
    Review { song_id: String, index: u32 },
    ReviewPart { revision: String, index: u32 },
    AcceptParts { revision: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PlaybackIdentity {
    pub song_id: String,
    pub revision: String,
    pub arrangement: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Occurrence {
    pub order_position: u32,
    pub slide_index: u32,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PreviewBinding {
    pub snapshot: String,
    pub identity: PlaybackIdentity,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PreviewState {
    pub missing_marker: Option<u8>,
    pub revision: String,
    pub target: Option<PreviewTarget>,
    pub slide_count: u32,
    pub library: Option<PreviewBinding>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SlidePage {
    pub slides: Vec<Slide>,
    pub next_offset: Option<u32>,
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum LiveOrigin {
    Queue {
        entry: u32,
        slide_id: u32,
    },
    Library {
        identity: PlaybackIdentity,
        index: u32,
        occurrence: Occurrence,
    },
    Draft {
        index: u32,
    },
    Removed,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum PresentationAction {
    Draft {
        title: String,
        body: String,
        scripture: bool,
        #[serde(rename = "splitOnBlankLines")]
        split_on_blank_lines: bool,
        index: u32,
    },
    Publish {
        #[serde(rename = "slideId")]
        slide_id: u32,
    },
    Library {
        #[serde(rename = "songId")]
        song_id: String,
        index: u32,
    },
    #[serde(rename_all = "camelCase")]
    LibraryPart {
        snapshot: String,
        index: u32,
    },
    PublishPreview {
        revision: String,
    },
    Previous,
    Next,
    Stop,
    SetBlackout {
        enabled: bool,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum OutputStatus {
    #[default]
    Stopped,
    Opening,
    Active,
    Unavailable,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct OperatorSnapshot {
    pub revision: String,
    pub frame_revision: String,
    pub live_slide: Slide,
    pub live_origin: LiveOrigin,
    pub can_previous: bool,
    pub can_next: bool,
    pub playing: bool,
    pub confirmed: bool,
    pub blackout: bool,
    pub output: OutputStatus,
    pub slide_count: u32,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct OperatorBootstrap {
    #[serde(rename = "queueRevision")]
    pub queue_revision: String,
    pub state: OperatorSnapshot,
    pub preview: PreviewState,
    #[serde(rename = "remainingCapacity")]
    pub remaining_capacity: u32,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct AudienceSnapshot {
    pub revision: String,
    pub slide: Slide,
    pub blackout: bool,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ProjectionFrame {
    pub snapshot: AudienceSnapshot,
    pub canvas: CanvasSize,
    pub token: String,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SongMatch {
    pub id: String,
    pub title: String,
    pub book: String,
    pub number: String,
    pub author: String,
    #[serde(rename = "titleExcerpt")]
    pub title_excerpt: bool,
    pub review: Option<SongReview>,
    pub playback: Option<PlaybackIdentity>,
    pub preparation: Option<SongPreparation>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SongPreparation {
    pub revision: String,
    pub choices: Vec<ArrangementChoice>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ArrangementChoice {
    pub id: String,
    pub name: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SongReview {
    pub state: String,
    pub reason: String,
    pub field: String,
}

#[derive(Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct LibraryRecovery {
    pub path: String,
    pub detail: String,
    pub readable: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SongSearchPage {
    pub songs: Vec<SongMatch>,
    pub has_more: bool,
    pub recovery: Option<LibraryRecovery>,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ImportSummary {
    pub imported: u32,
    pub duplicates: u32,
    pub invalid: u32,
    pub unmapped: u32,
    pub order_rejected: u32,
    pub order_issue: Option<String>,
    pub retained_for_review: u32,
    pub skipped_review: u32,
    pub identity_conflicts: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ImportPreview {
    pub token: String,
    pub ready: u32,
    pub review: u32,
    pub invalid: u32,
    pub unmapped: u32,
    pub details: Vec<String>,
    pub items: Vec<ImportItem>,
    pub previous_offset: Option<u32>,
    pub next_offset: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ImportItem {
    pub index: u32,
    pub source_index: u32,
    pub title: String,
    pub review: Option<SongReview>,
    pub identity_conflict: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct IncomingSong {
    pub parts: Vec<String>,
    pub review: Option<SongReview>,
    pub existing_id: Option<String>,
    pub existing_review: bool,
    pub identity_conflict: bool,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SongInspection {
    pub parts: Vec<String>,
    pub review: SongReview,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct QueuedSong {
    pub presentation: OperatorBootstrap,
    pub first_slide_id: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct AppInfo {
    name: String,
    version: String,
    platform: String,
    architecture: String,
}

impl AppInfo {
    pub fn new(name: &str, version: String) -> Self {
        Self {
            name: name.into(),
            version,
            platform: std::env::consts::OS.into(),
            architecture: std::env::consts::ARCH.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ts_rs::{Config, TS};

    #[test]
    fn preview_wire_targets() {
        use serde_json::json;
        let revision = "9007199254740993";
        for target in [
            json!({"kind":"queue","slideId":1}),
            json!({"kind":"library","songId":"1","index":0}),
            json!({"kind":"libraryPart","snapshot":revision,"index":2}),
            json!({"kind":"review","songId":"2","index":0}),
            json!({"kind":"reviewPart","revision":revision,"index":1}),
            json!({"kind":"acceptParts","revision":revision}),
        ] {
            let Routing::Preview { target: decoded } =
                serde_json::from_value(json!({"kind":"preview","target":target})).unwrap()
            else {
                panic!("expected preview")
            };
            assert_eq!(json!(decoded), target);
        }
        assert!(json!(None::<PreviewState>).is_null());
        assert!(json!(()).is_null());
    }

    #[test]
    fn app_info_binding() {
        let binding = AppInfo::export_to_string(&Config::default()).unwrap();
        for field in ["name", "version", "platform", "architecture"] {
            assert!(binding.contains(&format!("{field}: string")));
        }
        if let Some(dir) = std::env::var_os("PSALMOPEN_BINDINGS_OUT") {
            let config = Config::default().with_out_dir(dir);
            AppInfo::export_all(&config).unwrap();
            OperatorBootstrap::export_all(&config).unwrap();
            AudienceSnapshot::export_all(&config).unwrap();
            ProjectionFrame::export_all(&config).unwrap();
            SlidePage::export_all(&config).unwrap();
            PresentationAction::export_all(&config).unwrap();
            SongSearchPage::export_all(&config).unwrap();
            ImportSummary::export_all(&config).unwrap();
            ImportPreview::export_all(&config).unwrap();
            IncomingSong::export_all(&config).unwrap();
            SongInspection::export_all(&config).unwrap();
            QueuedSong::export_all(&config).unwrap();
            QueueEdit::export_all(&config).unwrap();
            Screen::export_all(&config).unwrap();
            Routing::export_all(&config).unwrap();
        }
    }

    #[test]
    fn presentation_contract_uses_tagged_actions_and_string_revisions() {
        let action: PresentationAction =
            serde_json::from_value(serde_json::json!({"kind": "publish", "slideId": 2})).unwrap();
        let mut session = crate::presentation::Session::default();
        session.apply(action).unwrap();
        let operator = serde_json::to_value(session.operator()).unwrap();
        assert_eq!(operator["liveSlide"]["id"], 2);
        assert_eq!(operator["revision"], "1");
        assert_eq!(operator["frameRevision"], "1");
        assert_eq!(
            operator["liveOrigin"],
            serde_json::json!({"kind":"queue","entry":2,"slideId":2})
        );
        assert_eq!(operator["canNext"], true);
        assert_eq!(operator["canPrevious"], true);
        let audience = serde_json::to_value(session.audience()).unwrap();
        assert_eq!(audience["slide"]["id"], 2);
        assert_eq!(audience["revision"], "1");
        assert_eq!(audience.as_object().unwrap().len(), 3);
    }

    #[test]
    fn preview_and_library_contract_use_string_song_ids_and_camel_case_fields() {
        let target = serde_json::json!({"kind":"library","songId":"9007199254740993","index":1});
        let action: PresentationAction = serde_json::from_value(target.clone()).unwrap();
        assert!(
            matches!(action, PresentationAction::Library { song_id, index: 1 } if song_id == "9007199254740993")
        );
        let route: Routing =
            serde_json::from_value(serde_json::json!({"kind":"preview","target":target})).unwrap();
        let Routing::Preview { target: decoded } = route else {
            panic!("Expected preview route")
        };
        assert_eq!(serde_json::to_value(decoded).unwrap(), target);
        assert_eq!(
            serde_json::to_value(None::<PreviewState>).unwrap(),
            serde_json::Value::Null
        );
    }

    #[test]
    fn serializes_package_and_target_as_four_strings() {
        let info = AppInfo::new("PsalmOpen", "1.2.3".into());
        assert_eq!(
            serde_json::to_value(info).unwrap(),
            serde_json::json!({
                "name": "PsalmOpen",
                "version": "1.2.3",
                "platform": std::env::consts::OS,
                "architecture": std::env::consts::ARCH,
            })
        );
    }
}
