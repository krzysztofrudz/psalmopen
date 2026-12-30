use crate::{
    contracts::{
        AudienceSnapshot, OperatorBootstrap, OperatorSnapshot, OutputStatus, PresentationAction,
        QueuedSong,
    },
    library, local_page,
    presentation::Session,
};
use std::{
    sync::{Mutex, MutexGuard, mpsc},
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
    async_runtime,
};

const AUDIENCE: &str = "audience";

#[derive(Default)]
pub(crate) struct Desktop {
    pub(crate) session: Session,
    instance: Option<String>,
    creating: bool,
    timeout: Option<mpsc::Sender<()>>,
}

#[derive(Default)]
pub struct Presentation(Mutex<Desktop>);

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
    {
        let mut desktop = desktop(app)?;
        desktop.instance = None;
        desktop.timeout = None;
        desktop.session.set_output(output);
    }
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
            .instance
            .as_ref()
            .map(|_| desktop.session.audience())
    };
    if let Some(snapshot) = audience
        && let Err(error) = app.emit_to(AUDIENCE, "audience-changed", &snapshot)
    {
        eprintln!("Could not update audience: {error}");
        let _ = retire(app, OutputStatus::Unavailable);
    }
    notify_operator(app)?;
    Ok(desktop(app)?.session.operator())
}

fn notify_operator(app: &AppHandle) -> Result<(), String> {
    // Tauri matches event subscription targets; use a signal, not operator-only data.
    app.emit_to("main", "operator-changed", ())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn operator_bootstrap(app: AppHandle) -> Result<OperatorBootstrap, String> {
    Ok(desktop(&app)?.session.bootstrap())
}

#[tauri::command]
pub fn preview_text(
    title: String,
    body: String,
    scripture: bool,
    split_on_blank_lines: bool,
) -> Result<Vec<crate::contracts::Slide>, String> {
    crate::presentation::draft(&title, &body, scripture, split_on_blank_lines, 1)
        .map_err(str::to_owned)
}

#[tauri::command]
pub fn edit_queue(
    app: AppHandle,
    edit: crate::contracts::QueueEdit,
) -> Result<OperatorBootstrap, String> {
    let mut desktop = desktop(&app)?;
    desktop.session.edit(edit)?;
    Ok(desktop.session.bootstrap())
}

#[tauri::command]
pub async fn enqueue_song(app: AppHandle, id: String) -> Result<QueuedSong, String> {
    let song = library::read_song(app.clone(), id)
        .await
        .map_err(|_| "Cannot read stored song")?;
    on_main(&app, move |app| {
        let queued = {
            let mut desktop = desktop(app)?;
            let first_slide_id = desktop.session.enqueue(&song.title, &song.verses)?;
            QueuedSong {
                first_slide_id,
                presentation: desktop.session.bootstrap(),
            }
        };
        // Appending never changes the audience frame, so no audience delivery is required.
        if let Err(error) = notify_operator(app) {
            eprintln!("Could not notify the operator after queueing: {error}");
        }
        Ok(queued)
    })
    .await
}

#[tauri::command]
pub fn operator_snapshot(app: AppHandle) -> Result<OperatorSnapshot, String> {
    Ok(desktop(&app)?.session.operator())
}

#[tauri::command]
pub fn audience_snapshot(app: AppHandle, instance: String) -> Result<AudienceSnapshot, String> {
    let desktop = desktop(&app)?;
    if desktop.instance.as_deref() != Some(&instance) {
        return Err("The audience window is no longer active".into());
    }
    Ok(desktop.session.audience())
}

#[tauri::command]
pub async fn presentation_action(
    app: AppHandle,
    action: PresentationAction,
) -> Result<OperatorSnapshot, String> {
    let library_play = if let PresentationAction::Library { song_id, index } = &action {
        let request = desktop(&app)?.session.begin_library_play();
        let song = library::read_song(app.clone(), song_id.clone()).await;
        Some((request, song_id.clone(), song, *index))
    } else {
        None
    };
    on_main(&app, move |app| {
        let changed = {
            let mut desktop = desktop(app)?;
            let session = &mut desktop.session;
            if let Some((request, song_id, song, index)) = library_play {
                if !session.library_request_is_current(request) {
                    return Ok(session.operator());
                }
                session.play_library(
                    request,
                    song_id,
                    song.map_err(|_| "Cannot read stored song")?,
                    index,
                )?
            } else {
                session.apply(action)?
            }
        };
        if changed {
            publish(app)
        } else {
            Ok(desktop(app)?.session.operator())
        }
    })
    .await
}

fn watch_opening(app: &AppHandle, instance: String) -> Result<(), String> {
    let (sender, receiver) = mpsc::channel();
    desktop(app)?.timeout = Some(sender);
    let handle = app.clone();
    std::thread::spawn(move || {
        if receiver.recv_timeout(Duration::from_secs(10)) == Err(mpsc::RecvTimeoutError::Timeout) {
            let app = handle.clone();
            let _ = handle.run_on_main_thread(move || {
                let timed_out = desktop(&app).is_ok_and(|desktop| {
                    desktop.instance.as_deref() == Some(&instance)
                        && desktop.session.output() == OutputStatus::Opening
                });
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
        let instance = {
            let mut desktop = desktop(app)?;
            if desktop.creating || desktop.instance.is_some() {
                return Ok(None);
            }
            if app.get_webview_window(AUDIENCE).is_some() {
                return Err("Wait for the audience window to close".into());
            }
            desktop.session.set_output(OutputStatus::Opening);
            let instance = desktop.session.operator().revision;
            desktop.instance = Some(instance.clone());
            desktop.creating = true;
            instance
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
                let current = desktop(&handle).is_ok_and(|mut desktop| {
                    if desktop.instance.as_deref() != Some(&window_instance) {
                        return false;
                    }
                    desktop.instance = None;
                    desktop.timeout = None;
                    desktop.session.set_output(OutputStatus::Stopped);
                    true
                });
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
        let current = {
            let mut desktop = desktop(app)?;
            desktop.creating = false;
            desktop.instance.as_deref() == Some(&instance)
        };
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
        {
            let desktop = desktop(app)?;
            if window.label() != AUDIENCE || desktop.instance.as_deref() != Some(&instance) {
                return Err("The audience window is no longer active".into());
            }
            if revision.is_some()
                && (desktop.creating || revision != Some(desktop.session.audience().revision))
            {
                return Ok(false);
            }
        }
        if revision.is_none() {
            retire(app, OutputStatus::Unavailable)?;
        } else if desktop(app)?.session.output() == OutputStatus::Active {
            if desktop(app)?
                .session
                .acknowledge(revision.as_deref().unwrap_or_default())
            {
                notify_operator(app)?;
            }
            return Ok(true);
        } else if let Err(error) = window.show() {
            let _ = retire(app, OutputStatus::Unavailable);
            let _ = publish(app);
            return Err(error.to_string());
        } else {
            let mut desktop = desktop(app)?;
            desktop.timeout = None;
            desktop.session.set_output(OutputStatus::Active);
            desktop
                .session
                .acknowledge(revision.as_deref().unwrap_or_default());
        }
        publish(app)?;
        Ok(true)
    })
    .await
}
