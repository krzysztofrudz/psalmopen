use crate::{
    contracts::{
        AudienceSnapshot, CanvasSize, PreviewState, PreviewTarget, ProjectionFrame, Role, Routing,
        Screen,
    },
    library, local_page,
    presentation_ipc::desktop,
};
use std::{collections::HashMap, sync::Mutex, time::Duration};
use tauri::{
    AppHandle, Manager, Monitor, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct DisplayMode {
    size: PhysicalSize<u32>,
    scale: f64,
}

impl DisplayMode {
    fn for_monitor(monitor: &Monitor) -> Self {
        Self {
            size: *monitor.size(),
            scale: monitor.scale_factor(),
        }
    }

    fn canvas(self) -> CanvasSize {
        let logical = self.size.to_logical::<f64>(self.scale);
        CanvasSize {
            width: (logical.width.round() as u32).max(1),
            height: (logical.height.round() as u32).max(1),
        }
    }
}

struct Output {
    role: Role,
    label: String,
    acknowledged: Option<String>,
    mode: DisplayMode,
    mode_revision: u64,
}

impl Output {
    fn update_mode(&mut self, mode: DisplayMode) {
        if self.mode != mode {
            self.mode = mode;
            self.mode_revision += 1;
            self.acknowledged = None;
        }
    }

    fn frame(
        &mut self,
        snapshot: AudienceSnapshot,
        shown: Option<&str>,
    ) -> Option<ProjectionFrame> {
        let canvas = self.mode.canvas();
        let token = format!(
            "{}:{}:{}x{}",
            snapshot.revision, self.mode_revision, canvas.width, canvas.height
        );
        if shown == Some(token.as_str()) {
            self.acknowledged = Some(snapshot.revision);
            None
        } else {
            Some(ProjectionFrame {
                snapshot,
                canvas,
                token,
            })
        }
    }
}

#[derive(Default)]
struct Layout {
    routes: HashMap<String, Output>,
    counter: u64,
}

#[derive(Default)]
pub struct Map(Mutex<Layout>);

fn layout(app: &AppHandle) -> Result<std::sync::MutexGuard<'_, Layout>, String> {
    app.state::<Map>()
        .inner()
        .0
        .lock()
        .map_err(|e| e.to_string())
}

fn key(m: &Monitor) -> String {
    format!("{:?}:{:?}", m.name(), m.position())
}

fn monitors(app: &AppHandle) -> Result<(String, Vec<Monitor>), String> {
    let operator = app.get_webview_window("main").ok_or("Missing operator")?;
    let current = operator
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or("Unknown operator display")?;
    let mut list = operator.available_monitors().map_err(|e| e.to_string())?;
    list.sort_by_key(|m| {
        (
            m.position().x != 0 || m.position().y != 0,
            m.position().x,
            m.position().y,
        )
    });
    Ok((key(&current), list))
}

#[cfg(target_os = "macos")]
fn appkit_screen(m: &Monitor) -> Option<objc2::rc::Retained<objc2_app_kit::NSScreen>> {
    let screens = objc2_app_kit::NSScreen::screens(objc2::MainThreadMarker::new()?);
    let top = screens.firstObject()?.frame().size.height;
    let pos = m.position().to_logical::<f64>(m.scale_factor());
    screens.iter().find(|screen| {
        let frame = screen.frame();
        (frame.origin.x - pos.x).abs() < 1.0
            && (top - frame.origin.y - frame.size.height - pos.y).abs() < 1.0
    })
}

async fn names(app: &AppHandle, list: &[Monitor]) -> Result<Vec<String>, String> {
    let monitors = list.to_vec();
    crate::presentation_ipc::on_main(app, move |_| {
        Ok(monitors
            .iter()
            .map(|m| {
                #[cfg(target_os = "macos")]
                if let Some(screen) = appkit_screen(m) {
                    return screen.localizedName().to_string();
                }
                m.name().cloned().unwrap_or_else(|| "Display".into())
            })
            .collect())
    })
    .await
}

async fn show(window: &WebviewWindow, m: &Monitor, badge: bool) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSStatusWindowLevel, NSWindow};

        let monitor = m.clone();
        let handle = window.clone();
        crate::presentation_ipc::on_main(window.app_handle(), move |_| {
            let mut frame = appkit_screen(&monitor)
                .ok_or("Display disconnected")?
                .frame();
            if badge {
                frame.origin.x += (frame.size.width - 560.) / 2.;
                frame.origin.y += (frame.size.height - 170.) / 2.;
                frame.size.width = 560.;
                frame.size.height = 170.;
            }
            let ptr = handle.ns_window().map_err(|e| e.to_string())?;
            // SAFETY: Tauri owns this NSWindow; the handle stays alive on the main thread.
            let native = unsafe { &*ptr.cast::<NSWindow>() };
            // Floating windows sit below the menu bar and its status items. Identification
            // badges must sit above projection windows, even when a route is resized.
            native.setLevel(NSStatusWindowLevel + if badge { 2 } else { 1 });
            native.setFrame_display(frame, true);
            native.orderFrontRegardless();
            Ok(())
        })
        .await
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (m, badge);
        window.show().map_err(|e| e.to_string())
    }
}

fn close(app: &AppHandle, target: &str) -> Result<(), String> {
    let removed = layout(app)?.routes.remove(target);
    if let Some(output) = removed
        && let Some(window) = app.get_webview_window(&output.label)
    {
        let _ = window.hide();
        window.destroy().map_err(|e| e.to_string())?;
    }
    Ok(())
}

async fn refresh_modes(app: &AppHandle, monitors: &[Monitor]) -> Result<(), String> {
    for monitor in monitors {
        let target = key(monitor);
        let mode = DisplayMode::for_monitor(monitor);
        let label = layout(app)?
            .routes
            .get(&target)
            .filter(|output| output.mode != mode)
            .map(|output| output.label.clone());
        let Some(window) = label.and_then(|label| app.get_webview_window(&label)) else {
            continue;
        };
        #[cfg(not(target_os = "macos"))]
        window
            .set_size(mode.size)
            .map_err(|error| error.to_string())?;
        if let Err(error) = show(&window, monitor, false).await {
            // A detach during native placement is already handled by routing.
            if app.get_webview_window(window.label()).is_none() {
                continue;
            }
            return Err(error);
        }
        if let Some(output) = layout(app)?.routes.get_mut(&target)
            && output.label == window.label()
        {
            output.update_mode(mode);
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn screens(app: AppHandle) -> Result<Vec<Screen>, String> {
    let (operator, list) = monitors(&app)?;
    let names = names(&app, &list).await?;
    let stale: Vec<_> = layout(&app)?
        .routes
        .iter()
        .filter(|(k, route)| {
            **k == operator
                || !list.iter().any(|m| key(m) == **k)
                || app.get_webview_window(&route.label).is_none()
        })
        .map(|(k, _)| k.clone())
        .collect();
    for k in stale {
        close(&app, &k)?;
    }
    refresh_modes(&app, &list).await?;
    let map = layout(&app)?;
    let (live, preview) = {
        let desktop = desktop(&app)?;
        (
            desktop.session.audience().revision,
            desktop.session.preview_revision(),
        )
    };
    crate::wire::checked(
        list.iter()
            .enumerate()
            .map(|(i, m)| {
                let k = key(m);
                let route = map.routes.get(&k);
                Screen {
                    operator: k == operator,
                    key: k,
                    number: i as u32 + 1,
                    name: names[i].clone(),
                    role: route.map(|r| r.role),
                    canvas: route.map(|r| r.mode.canvas()),
                    confirmed: route.is_some_and(|r| {
                        r.acknowledged.as_ref().is_some_and(|ack| match r.role {
                            Role::Live => *ack == live,
                            Role::Preview => *ack == preview,
                        })
                    }),
                    acknowledged_revision: route.and_then(|route| route.acknowledged.clone()),
                }
            })
            .collect(),
    )
}

fn create(app: &AppHandle, m: &Monitor, badge: Option<String>) -> Result<WebviewWindow, String> {
    let number = {
        let mut map = layout(app)?;
        map.counter += 1;
        map.counter
    };
    let kind = if badge.is_some() {
        "badge"
    } else {
        "projection"
    };
    let mut builder = WebviewWindowBuilder::new(
        app,
        format!("{kind}-{number}"),
        WebviewUrl::App("index.html".into()),
    )
    .decorations(false)
    .visible(false)
    .focused(false)
    .resizable(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .background_color(tauri::window::Color(0, 0, 0, 255))
    .on_navigation(local_page);
    let mut size = *m.size();
    let mut pos = *m.position();
    if let Some(text) = badge {
        builder = builder.initialization_script(format!(
            "window.__BADGE__={};",
            serde_json::to_string(&text).map_err(|e| e.to_string())?
        ));
        let width = (560.0 * m.scale_factor()) as u32;
        let height = (170.0 * m.scale_factor()) as u32;
        pos.x += size.width.saturating_sub(width) as i32 / 2;
        pos.y += size.height.saturating_sub(height) as i32 / 2;
        size.width = size.width.min(width);
        size.height = size.height.min(height);
    }
    let window = builder.build().map_err(|e| e.to_string())?;
    if let Err(e) = window
        .set_position(pos)
        .and_then(|_| window.set_size(size))
        .and_then(|_| window.set_ignore_cursor_events(true))
    {
        let _ = window.destroy();
        return Err(e.to_string());
    }
    Ok(window)
}

#[tauri::command]
pub async fn route(app: AppHandle, command: Routing) -> Result<Option<PreviewState>, String> {
    match command {
        Routing::Preview { target } => {
            if let PreviewTarget::Review { song_id, index: 0 } = &target {
                let id = library::song_id(song_id)?;
                let request = desktop(&app)?.session.begin_preview();
                let parts = library::read_review(app.clone(), id).await;
                let mut desktop = desktop(&app)?;
                if !desktop.session.preview_request_is_current(request) {
                    return Ok(None);
                }
                return desktop
                    .session
                    .review_preview(request, id.to_string(), parts?)
                    .map_err(str::to_owned);
            }
            let (request, read_id) = {
                let mut desktop = desktop(&app)?;
                let session = &mut desktop.session;
                let request = session.begin_preview();
                match &target {
                    PreviewTarget::Library { song_id, index } => {
                        if *index != 0 {
                            return Err("Stale preview".into());
                        }
                        (request, library::song_id(song_id)?.to_string())
                    }
                    _ => {
                        return session
                            .select_preview(request, target, None)
                            .map_err(str::to_owned);
                    }
                }
            };
            let song = library::read_song(app.clone(), read_id.clone()).await;
            let mut desktop = desktop(&app)?;
            let session = &mut desktop.session;
            if !session.preview_request_is_current(request) {
                return Ok(None);
            }
            return session
                .select_preview(
                    request,
                    PreviewTarget::Library {
                        song_id: read_id,
                        index: 0,
                    },
                    Some(song.map_err(|error| {
                        if error == "arrangement-required" {
                            error
                        } else {
                            "Cannot read stored song".into()
                        }
                    })?),
                )
                .map_err(str::to_owned);
        }
        Routing::Detach { key: target } => {
            let keys: Vec<_> = layout(&app)?.routes.keys().cloned().collect();
            for k in keys {
                if target.is_none() || target.as_ref() == Some(&k) {
                    close(&app, &k)?;
                }
            }
        }
        Routing::Identify { key: target } => {
            let (_, list) = monitors(&app)?;
            let names = names(&app, &list).await?;
            for (i, m) in list.iter().enumerate() {
                if target.as_ref().is_some_and(|k| *k != key(m)) {
                    continue;
                }
                let window = create(&app, m, Some(format!("{} · {}", i + 1, names[i])))?;
                show(&window, m, true).await?;
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(5));
                    let _ = window.destroy();
                });
            }
        }
        Routing::Assign {
            key: target,
            role,
            source,
        } => {
            let (operator, list) = monitors(&app)?;
            if target == operator {
                return Err("Keep the operator display free".into());
            }
            let m = list
                .iter()
                .find(|m| key(m) == target)
                .ok_or("Display disconnected")?;
            if let Some(k) = &source
                && layout(&app)?.routes.get(k).map(|r| r.role) != Some(role)
            {
                return Err("Source changed".into());
            }
            let window = create(&app, m, None)?;
            close(&app, &target)?;
            layout(&app)?.routes.insert(
                target.clone(),
                Output {
                    label: window.label().to_owned(),
                    role,
                    acknowledged: None,
                    mode: DisplayMode::for_monitor(m),
                    mode_revision: 0,
                },
            );
            if let Err(error) = show(&window, m, false).await {
                close(&app, &target)?;
                return Err(error.to_string());
            }
            if let Some(k) = source
                && k != target
            {
                close(&app, &k)?;
            }
        }
    }
    Ok(None)
}

#[tauri::command]
pub fn output_frame(
    window: WebviewWindow,
    shown: Option<String>,
) -> Result<Option<ProjectionFrame>, String> {
    let app = window.app_handle();
    let mut map = layout(app)?;
    let Some(route) = map.routes.values_mut().find(|r| r.label == window.label()) else {
        return Ok(None);
    };
    let state = desktop(app)?;
    let frame = match route.role {
        Role::Live => state.session.audience(),
        Role::Preview => state.session.preview_frame(),
    };
    crate::wire::checked(route.frame(frame, shown.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::Session;

    #[test]
    fn a_mode_change_reissues_the_same_slide_with_new_canvas_dimensions() {
        let mut output = Output {
            role: Role::Live,
            label: "projection-1".into(),
            acknowledged: None,
            mode_revision: 0,
            mode: DisplayMode {
                size: PhysicalSize::new(2400, 1800),
                scale: 2.0,
            },
        };
        let session = Session::default();
        let first = output.frame(session.audience(), None).unwrap();
        assert_eq!(
            first.canvas,
            CanvasSize {
                width: 1200,
                height: 900
            }
        );
        assert!(
            output
                .frame(session.audience(), Some(&first.token))
                .is_none()
        );
        assert_eq!(
            output.acknowledged.as_deref(),
            Some(first.snapshot.revision.as_str())
        );

        output.update_mode(DisplayMode {
            size: PhysicalSize::new(3200, 1800),
            scale: 2.0,
        });
        assert_eq!(output.acknowledged, None);
        let second = output
            .frame(session.audience(), Some(&first.token))
            .unwrap();
        assert_eq!(second.snapshot.revision, first.snapshot.revision);
        assert_eq!(
            second.canvas,
            CanvasSize {
                width: 1600,
                height: 900
            }
        );
        assert_ne!(second.token, first.token);
        assert!(
            output
                .frame(session.audience(), Some(&second.token))
                .is_none()
        );
        output.update_mode(DisplayMode {
            size: PhysicalSize::new(2400, 1800),
            scale: 2.0,
        });
        assert!(
            output
                .frame(session.audience(), Some(&first.token))
                .is_some()
        );
        assert!(output.acknowledged.is_none());
    }

    #[test]
    fn clearing_a_preview_replaces_the_rendered_frame_without_changing_live() {
        let mut output = Output {
            role: Role::Preview,
            label: "projection-1".into(),
            acknowledged: None,
            mode: DisplayMode {
                size: PhysicalSize::new(1200, 900),
                scale: 1.0,
            },
            mode_revision: 0,
        };
        let mut session = Session::default();
        let before = output.frame(session.preview_frame(), None).unwrap();
        session
            .edit(crate::contracts::QueueEdit::Remove { entry: 1 })
            .unwrap();
        let cleared = output
            .frame(session.preview_frame(), Some(&before.token))
            .unwrap();
        assert!(cleared.snapshot.blackout && cleared.snapshot.slide.text.is_empty());
        assert_eq!(session.audience().revision, "0");
        assert!(!session.audience().blackout);
    }
}
