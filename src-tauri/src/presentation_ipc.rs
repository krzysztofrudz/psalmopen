use crate::{
    contracts::{
        AudienceSnapshot, OperatorBootstrap, OperatorSnapshot, OutputStatus, PresentationAction,
        PreviewState, QueuedSong, Routing, SlidePage,
    },
    library, local_page,
    presentation::{PendingPreview, PreparedPreview, PreviewData, Session},
    wire,
};
use serde::Deserialize;
use std::{
    sync::{Mutex, MutexGuard, mpsc},
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
    async_runtime,
    ipc::{Invoke, InvokeBody},
};

const AUDIENCE: &str = "audience";
const OPEN_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, PartialEq)]
enum Ready {
    Retry,
    Fail,
    Active(bool),
    Reveal,
}

impl Desktop {
    fn reserve(&mut self, exists: bool) -> Result<Option<String>, String> {
        if self.audience.creating.is_some() || self.audience.instance.is_some() {
            return Ok(None);
        }
        if exists {
            return Err("Wait for the audience window to close".into());
        }
        self.session.set_output(OutputStatus::Opening);
        let instance = self.session.operator().revision;
        self.audience.instance = Some(instance.clone());
        self.audience.creating = Some(instance.clone());
        Ok(Some(instance))
    }

    fn opening(&self, instance: &str) -> bool {
        self.audience.instance.as_deref() == Some(instance)
            && self.session.output() == OutputStatus::Opening
    }

    fn created(&mut self, instance: &str) -> bool {
        if self.audience.creating.as_deref() != Some(instance) {
            return false;
        }
        self.audience.creating = None;
        self.opening(instance)
    }

    fn retire(&mut self, status: OutputStatus) {
        self.audience.instance = None;
        self.audience.timeout = None;
        self.session.set_output(status);
    }

    fn destroyed(&mut self, instance: &str) -> bool {
        if self.audience.instance.as_deref() != Some(instance) {
            return false;
        }
        self.retire(OutputStatus::Stopped);
        true
    }

    fn ready(
        &mut self,
        label: &str,
        instance: &str,
        revision: Option<&str>,
    ) -> Result<Ready, String> {
        if label != AUDIENCE || self.audience.instance.as_deref() != Some(instance) {
            return Err("The audience window is no longer active".into());
        }
        let Some(revision) = revision else {
            return Ok(Ready::Fail);
        };
        if self.audience.creating.is_some() || revision != self.session.audience().revision {
            return Ok(Ready::Retry);
        }
        if self.session.output() == OutputStatus::Active {
            return Ok(Ready::Active(self.session.acknowledge(revision)));
        }
        Ok(Ready::Reveal)
    }

    fn activate(&mut self, instance: &str, revision: &str) -> bool {
        if !self.opening(instance) || revision != self.session.audience().revision {
            return false;
        }
        self.audience.timeout = None;
        self.session.set_output(OutputStatus::Active);
        self.session.acknowledge(revision)
    }
}

#[derive(Default)]
pub(crate) struct Desktop {
    pub(crate) session: Session,
    audience: AudienceWindow,
}

#[derive(Default)]
struct AudienceWindow {
    instance: Option<String>,
    creating: Option<String>,
    timeout: Option<mpsc::Sender<()>>,
}

#[derive(Default)]
pub struct Presentation(Mutex<Desktop>);

#[test]
fn retirement_during_creation_and_expired_callbacks() {
    let mut d = Desktop::default();
    assert!(d.reserve(true).is_err());
    let old = d.reserve(false).unwrap().unwrap();
    assert_eq!(d.ready(AUDIENCE, &old, Some("0")), Ok(Ready::Retry));
    d.retire(OutputStatus::Stopped);
    assert!(d.reserve(false).unwrap().is_none());
    assert!(!d.created(&old));
    let next = d.reserve(false).unwrap().unwrap();
    assert!(!d.created(&old) && !d.destroyed(&old) && !d.opening(&old));
    assert!(d.ready(AUDIENCE, &old, None).is_err());
    assert!(d.created(&next));
    assert_eq!(OPEN_TIMEOUT.as_secs(), 10);
    assert!(d.opening(&next));
    d.retire(OutputStatus::Unavailable);
    assert!(!d.activate(&next, "0"));
    assert_eq!(d.session.operator().frame_revision, "0");
}

#[test]
fn readiness_cancels_timeout_and_confirms_each_frame_once() {
    let mut d = Desktop::default();
    let id = d.reserve(false).unwrap().unwrap();
    assert!(d.created(&id));
    let (tx, rx) = mpsc::channel();
    d.audience.timeout = Some(tx);
    assert!(d.ready("main", &id, Some("0")).is_err());
    assert_eq!(d.ready(AUDIENCE, &id, Some("1")), Ok(Ready::Retry));
    assert_eq!(d.ready(AUDIENCE, &id, Some("0")), Ok(Ready::Reveal));
    assert!(d.activate(&id, "0"));
    assert!(rx.try_recv() == Err(mpsc::TryRecvError::Disconnected));
    assert!(!d.opening(&id));
    assert_eq!(d.ready(AUDIENCE, &id, Some("0")), Ok(Ready::Active(false)));
    assert_eq!(d.session.operator().revision, "3");
    d.session.apply(PresentationAction::Next).unwrap();
    assert_eq!(d.ready(AUDIENCE, &id, Some("1")), Ok(Ready::Active(true)));
    assert_eq!(d.session.operator().revision, "5");
    assert_eq!(d.session.operator().frame_revision, "1");
}

#[test]
fn failed_output_reopens_at_the_current_masked_or_stopped_frame() {
    for action in [
        PresentationAction::Stop,
        PresentationAction::SetBlackout { enabled: true },
    ] {
        let mut d = Desktop::default();
        d.session.apply(action).unwrap();
        let frame = serde_json::json!(d.session.audience());
        assert_eq!(frame["blackout"], true);
        let preview = serde_json::json!(d.session.bootstrap().preview);
        for stage in 0..4 {
            let id = d.reserve(false).unwrap().unwrap();
            assert!(d.created(&id));
            let revision = d.session.audience().revision;
            match stage {
                0 => (), // Creation failed.
                1 => assert_eq!(d.ready(AUDIENCE, &id, None), Ok(Ready::Fail)),
                2 => assert_eq!(d.ready(AUDIENCE, &id, Some(&revision)), Ok(Ready::Reveal)),
                _ => assert!(d.activate(&id, &revision)), // Delivery failed after reveal.
            }
            d.retire(OutputStatus::Unavailable);
            assert!(!d.session.operator().confirmed);
            assert_eq!(serde_json::json!(d.session.audience()), frame);
            assert_eq!(serde_json::json!(d.session.bootstrap().preview), preview);
        }
        let id = d.reserve(false).unwrap().unwrap();
        assert!(d.created(&id) && d.activate(&id, frame["revision"].as_str().unwrap()));
    }
}

pub(crate) fn desktop(app: &AppHandle) -> Result<MutexGuard<'_, Desktop>, String> {
    app.state::<Presentation>()
        .inner()
        .0
        .lock()
        .map_err(|error| error.to_string())
}

pub(crate) async fn on_main<T: Send + 'static>(
    app: &AppHandle,
    task: impl FnOnce(&AppHandle) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let (sender, mut receiver) = async_runtime::channel(1);
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let _ = sender.try_send(task(&handle));
    })
    .map_err(|error| error.to_string())?;
    receiver
        .recv()
        .await
        .ok_or_else(|| "The desktop window is unavailable".to_owned())?
}

fn retire(app: &AppHandle, output: OutputStatus) -> Result<(), String> {
    desktop(app)?.retire(output);
    if let Some(window) = app.get_webview_window(AUDIENCE) {
        let _ = window.hide();
        window.destroy().map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn publish(app: &AppHandle) -> Result<OperatorSnapshot, String> {
    let audience = {
        let desktop = desktop(app)?;
        desktop
            .audience
            .instance
            .as_ref()
            .map(|_| desktop.session.audience())
    };
    if let Some(snapshot) = audience {
        let result = wire::checked(snapshot).and_then(|frame| {
            app.emit_to(AUDIENCE, "audience-changed", &frame)
                .map_err(|error| error.to_string())
        });
        if let Err(error) = result {
            eprintln!("Could not update audience: {error}");
            let _ = retire(app, OutputStatus::Unavailable);
        }
    }
    notify_operator(app)?;
    wire::checked(desktop(app)?.session.operator())
}

fn notify_operator(app: &AppHandle) -> Result<(), String> {
    // Tauri matches event subscription targets; use a signal, not operator-only data.
    app.emit_to("main", "operator-changed", ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn operator_bootstrap(app: AppHandle) -> Result<OperatorBootstrap, String> {
    wire::checked(desktop(&app)?.session.bootstrap())
}

#[tauri::command]
pub fn slide_page(
    app: AppHandle,
    preview: bool,
    revision: String,
    offset: u32,
) -> Result<Option<SlidePage>, String> {
    desktop(&app)?
        .session
        .slide_page(preview, &revision, offset)
}

#[tauri::command]
pub fn preview_text(
    title: String,
    body: String,
    scripture: bool,
    split_on_blank_lines: bool,
    offset: u32,
) -> Result<SlidePage, String> {
    crate::presentation::draft_page(&title, &body, scripture, split_on_blank_lines, offset)
}

#[tauri::command]
pub fn edit_queue(
    app: AppHandle,
    edit: crate::contracts::QueueEdit,
) -> Result<OperatorBootstrap, String> {
    let mut desktop = desktop(&app)?;
    desktop.session.edit(edit)?;
    wire::checked(desktop.session.bootstrap())
}

#[tauri::command]
pub async fn enqueue_song(
    app: AppHandle,
    id: String,
    snapshot: Option<String>,
) -> Result<QueuedSong, String> {
    enum Source {
        Preview(String, String),
        Stored(library::StoredSong),
    }
    let source = match snapshot {
        Some(token) => Source::Preview(id, token),
        None => Source::Stored(
            library::read_song(app.clone(), id)
                .await
                .map_err(|_| "Cannot read stored song")?,
        ),
    };
    on_main(&app, move |app| {
        let queued = {
            let mut desktop = desktop(app)?;
            let first_slide_id = match source {
                Source::Stored(song) => desktop.session.enqueue(&song.title, &song.verses)?,
                Source::Preview(id, token) => desktop.session.enqueue_preview(&id, &token)?,
            };
            QueuedSong {
                first_slide_id,
                presentation: desktop.session.bootstrap(),
            }
        };
        // Appending never changes the audience frame, so no audience delivery is required.
        if let Err(error) = notify_operator(app) {
            eprintln!("Could not notify the operator after queueing: {error}");
        }
        wire::checked(queued)
    })
    .await
}

#[tauri::command]
pub fn operator_snapshot(app: AppHandle) -> Result<OperatorSnapshot, String> {
    wire::checked(desktop(&app)?.session.operator())
}

#[tauri::command]
pub fn audience_snapshot(app: AppHandle, instance: String) -> Result<AudienceSnapshot, String> {
    let desktop = desktop(&app)?;
    if desktop.audience.instance.as_deref() != Some(&instance) {
        return Err("The audience window is no longer active".into());
    }
    wire::checked(desktop.session.audience())
}

#[derive(Deserialize)]
struct RouteArguments {
    command: Routing,
}

fn decode_route(label: &str, body: &InvokeBody) -> Result<Routing, &'static str> {
    if label != "main" {
        return Err("Unauthorized route");
    }
    let InvokeBody::Json(payload) = body else {
        return Err("Invalid route");
    };
    RouteArguments::deserialize(payload)
        .map(|args| args.command)
        .map_err(|_| "Invalid route")
}

// Like presentation_action, Tauri has already checked the local capability here.
pub(crate) fn dispatch_route(invoke: Invoke<tauri::Wry>) -> bool {
    let Invoke {
        message, resolver, ..
    } = invoke;
    let app = message.webview_ref().app_handle().clone();
    match decode_route(message.webview_ref().label(), message.payload()) {
        Err(error) => resolver.reject(error),
        Ok(Routing::Preview { target }) => {
            let prepared = desktop(&app)
                .and_then(|mut d| d.session.prepare_preview(target).map_err(str::to_owned));
            match prepared {
                Err(error) => resolver.reject(error),
                Ok(PreparedPreview::Selected(state)) => resolver.resolve(state),
                Ok(PreparedPreview::Read(read)) => resolver.respond_async(async move {
                    read_preview(app, read).await.map_err(Into::into)
                }),
            }
        }
        Ok(command) => resolver.respond_async(async move {
            crate::displays::route(app, command)
                .await
                .map_err(Into::into)
        }),
    }
    true
}

async fn read_preview(
    app: AppHandle,
    read: PendingPreview,
) -> Result<Option<PreviewState>, String> {
    if !read.current(&desktop(&app)?.session) {
        return Ok(None);
    }
    let result = if read.review {
        library::read_review(app.clone(), read.id)
            .await
            .map(PreviewData::Review)
    } else {
        library::read_song(app.clone(), read.id.to_string())
            .await
            .map(PreviewData::Stored)
    };
    read.finish(&mut desktop(&app)?.session, result)
}

#[test]
fn route_requires_main_and_a_typed_envelope_before_admission() {
    let body = InvokeBody::Json(
        serde_json::json!({"command":{"kind":"preview","target":{"kind":"queue","slideId":1}}}),
    );
    assert!(decode_route("audience", &body).is_err());
    assert!(decode_route("main", &InvokeBody::Json(serde_json::json!({}))).is_err());
    for kind in ["identify", "detach", "assign"] {
        let body =
            InvokeBody::Json(serde_json::json!({"command":{"kind":kind,"key":"a","role":"live"}}));
        assert!(!matches!(
            decode_route("main", &body).unwrap(),
            Routing::Preview { .. }
        ));
    }
}

struct AcceptedAction {
    generation: Option<u64>,
    action: PresentationAction,
}

impl AcceptedAction {
    fn new(session: &mut Session, action: PresentationAction) -> Self {
        let generation = if matches!(action, PresentationAction::SetBlackout { .. }) {
            None
        } else {
            Some(session.begin_publication())
        };
        Self { generation, action }
    }

    fn complete(
        self,
        session: &mut Session,
        library_play: Option<Result<(String, library::StoredSong), String>>,
    ) -> Result<Option<bool>, String> {
        session.complete_publication(self.generation, |session| {
            if let Some(song) = library_play {
                let (song_id, song) = song?;
                Ok(session.play_library(
                    self.generation
                        .expect("library publication has a generation"),
                    song_id,
                    song,
                    0,
                )?)
            } else {
                Ok(session.apply_accepted(self.action)?)
            }
        })
    }
}

// Tauri calls this handler synchronously after checking the command capability.
// Register the intent here, before respond_async can reorder the work.
pub(crate) fn dispatch_presentation_action(invoke: Invoke<tauri::Wry>) -> bool {
    #[derive(serde::Deserialize)]
    struct Arguments {
        action: PresentationAction,
    }
    let Invoke {
        message, resolver, ..
    } = invoke;
    let InvokeBody::Json(payload) = message.payload() else {
        resolver.reject("Invalid presentation action");
        return true;
    };
    let Ok(Arguments { action }) = Arguments::deserialize(payload) else {
        resolver.reject("Invalid presentation action");
        return true;
    };
    let app = message.webview_ref().app_handle().clone();
    let accepted = match desktop(&app) {
        Ok(mut desktop) => AcceptedAction::new(&mut desktop.session, action),
        Err(error) => {
            resolver.reject(error);
            return true;
        }
    };
    resolver.respond_async(async move {
        execute_presentation_action(app, accepted)
            .await
            .map_err(Into::into)
    });
    true
}

async fn execute_presentation_action(
    app: AppHandle,
    accepted: AcceptedAction,
) -> Result<Option<OperatorSnapshot>, String> {
    let library_play = if let PresentationAction::Library { song_id, index } = &accepted.action {
        Some(
            async {
                if *index != 0 {
                    return Err("Stale preview".into());
                }
                let id = library::song_id(song_id)?.to_string();
                let song = library::read_song(app.clone(), id.clone())
                    .await
                    .map_err(|error| {
                        if error == "arrangement-required" {
                            error
                        } else {
                            "Cannot read stored song".into()
                        }
                    })?;
                Ok::<_, String>((id, song))
            }
            .await,
        )
    } else {
        None
    };
    on_main(&app, move |app| {
        let changed = {
            let mut desktop = desktop(app)?;
            accepted.complete(&mut desktop.session, library_play)?
        };
        match changed {
            Some(true) => publish(app).map(Some),
            Some(false) => wire::checked(desktop(app)?.session.operator()).map(Some),
            None => Ok(None),
        }
    })
    .await
}

#[cfg(test)]
#[test]
fn ipc_admission_order_survives_reversed_async_start_order() {
    use std::sync::Arc;

    let session = Arc::new(Mutex::new(Session::default()));
    let (play, stop) = {
        let mut session = session.lock().unwrap();
        let play = AcceptedAction::new(&mut session, PresentationAction::Publish { slide_id: 2 });
        let stop = AcceptedAction::new(&mut session, PresentationAction::Stop);
        (play, stop)
    };
    async_runtime::block_on(async {
        let (after_stop, mut before_play) = async_runtime::channel(1);
        let play_session = Arc::clone(&session);
        let play = async_runtime::spawn(async move {
            before_play.recv().await.unwrap();
            play.complete(&mut play_session.lock().unwrap(), None)
        });
        let stop_session = Arc::clone(&session);
        let stop = async_runtime::spawn(async move {
            let result = stop.complete(&mut stop_session.lock().unwrap(), None);
            after_stop.send(()).await.unwrap();
            result
        });
        assert_eq!(stop.await.unwrap(), Ok(Some(true)));
        assert_eq!(play.await.unwrap(), Ok(None));
    });
    let snapshot = session.lock().unwrap().operator();
    assert!(!snapshot.playing);
    assert_eq!(snapshot.live_slide.id, 1);
    assert_eq!(snapshot.frame_revision, "1");
}

fn watch_opening(app: &AppHandle, instance: String) -> Result<(), String> {
    let (sender, receiver) = mpsc::channel();
    desktop(app)?.audience.timeout = Some(sender);
    let handle = app.clone();
    std::thread::spawn(move || {
        if receiver.recv_timeout(OPEN_TIMEOUT) == Err(mpsc::RecvTimeoutError::Timeout) {
            let app = handle.clone();
            let _ = handle.run_on_main_thread(move || {
                let timed_out = desktop(&app).is_ok_and(|desktop| desktop.opening(&instance));
                if timed_out {
                    let _ = retire(&app, OutputStatus::Unavailable);
                    let _ = publish(&app);
                }
            });
        }
    });
    Ok(())
}

async fn open_audience(app: &AppHandle) -> Result<OperatorSnapshot, String> {
    let instance = on_main(app, |app| {
        let exists = app.get_webview_window(AUDIENCE).is_some();
        let Some(instance) = desktop(app)?.reserve(exists)? else {
            return Ok(None);
        };
        let _ = publish(app);
        Ok(Some(instance))
    })
    .await?;
    let Some(instance) = instance else {
        return operator_snapshot(app.clone());
    };

    // WebView2 window creation must not block a synchronous command on the UI thread.
    let handle = app.clone();
    let window_instance = instance.clone();
    let window = async_runtime::spawn_blocking(move || {
        let window =
            WebviewWindowBuilder::new(&handle, AUDIENCE, WebviewUrl::App("index.html".into()))
                .title("PsalmOpen — Audience")
                .inner_size(800.0, 450.0)
                .visible(false)
                .focused(false)
                .background_color(tauri::window::Color(0, 0, 0, 255))
                .on_navigation(local_page)
                .initialization_script(format!(
                    "window.__PSALMOPEN_AUDIENCE__ = '{window_instance}';"
                ))
                .build()?;
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Destroyed) {
                let current =
                    desktop(&handle).is_ok_and(|mut desktop| desktop.destroyed(&window_instance));
                if current {
                    let _ = publish(&handle);
                }
            }
        });
        Ok::<_, tauri::Error>(window)
    })
    .await
    .map_err(|error| error.to_string())
    .and_then(|result| result.map_err(|error| error.to_string()));

    on_main(app, move |app| {
        let current = desktop(app)?.created(&instance);
        match window {
            Ok(window) if !current => {
                let _ = window.destroy();
            }
            Ok(_) => watch_opening(app, instance)?,
            Err(error) => {
                eprintln!("Could not open audience window: {error}");
                if current {
                    retire(app, OutputStatus::Unavailable)?;
                }
            }
        }
        publish(app)
    })
    .await
}

#[tauri::command]
pub async fn set_virtual_output(app: AppHandle, enabled: bool) -> Result<OperatorSnapshot, String> {
    if enabled {
        return open_audience(&app).await;
    }
    on_main(&app, |app| {
        retire(app, OutputStatus::Stopped)?;
        publish(app)
    })
    .await
}

#[tauri::command]
pub async fn focus_audience(app: AppHandle) -> Result<(), String> {
    on_main(&app, |app| {
        if desktop(app)?.session.output() != OutputStatus::Active {
            return Err("The audience window is not active".into());
        }
        let window = app
            .get_webview_window(AUDIENCE)
            .ok_or("The audience window is closed")?;
        window.unminimize().map_err(|error| error.to_string())?;
        window.set_focus().map_err(|error| error.to_string())
    })
    .await
}

#[tauri::command]
pub async fn audience_ready(
    window: WebviewWindow,
    instance: String,
    revision: Option<String>,
) -> Result<bool, String> {
    let app = window.app_handle().clone();
    on_main(&app, move |app| {
        let decision = desktop(app)?.ready(window.label(), &instance, revision.as_deref())?;
        match decision {
            Ready::Retry => return Ok(false),
            Ready::Fail => retire(app, OutputStatus::Unavailable)?,
            Ready::Active(changed) => {
                if changed {
                    notify_operator(app)?;
                }
                return Ok(true);
            }
            Ready::Reveal => {
                if let Err(error) = window.show() {
                    let _ = retire(app, OutputStatus::Unavailable);
                    let _ = publish(app);
                    return Err(error.to_string());
                }
                if !desktop(app)?.activate(&instance, revision.as_deref().unwrap_or_default()) {
                    return Ok(false);
                }
            }
        }
        publish(app)?;
        Ok(true)
    })
    .await
}
