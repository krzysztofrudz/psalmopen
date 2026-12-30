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
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PreviewState {
    pub revision: String,
    pub target: Option<PreviewTarget>,
    pub slides: Vec<Slide>,
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum LiveOrigin {
    Queue { entry: u32, slide_id: u32 },
    Library { song_id: String, index: u32 },
    Draft { index: u32 },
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
    pub deck: Vec<Slide>,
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
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SongSearchPage {
    pub songs: Vec<SongMatch>,
    pub has_more: bool,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ImportSummary {
    pub imported: u32,
    pub duplicates: u32,
    pub invalid: u32,
    pub order_fallbacks: u32,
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
            PresentationAction::export_all(&config).unwrap();
            SongSearchPage::export_all(&config).unwrap();
            ImportSummary::export_all(&config).unwrap();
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
