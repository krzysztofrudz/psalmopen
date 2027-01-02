use crate::{
    contracts::{ProjectionFrame, Role, Routing, Screen},
    local_page,
    presentation_ipc::desktop,
};
use std::{collections::HashMap, sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager, Monitor, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::projection_frame::{DisplayMode, FrameState};

fn mode(m: &Monitor) -> DisplayMode {
    DisplayMode {
        width: m.size().width,
        height: m.size().height,
        scale: m.scale_factor(),
    }
}

struct Output {
    role: Role,
    label: String,
    frame: FrameState,
    observed: u64,
}

#[derive(Default)]
struct Layout {
    routes: HashMap<String, Output>,
    counter: u64,
    refresh: u64,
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
    let monitor = m.clone();
    let handle = window.clone();
    crate::presentation_ipc::on_main(window.app_handle(), move |_| {
        place(&handle, &monitor, badge)
    })
    .await
}

fn place(window: &WebviewWindow, m: &Monitor, badge: bool) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSStatusWindowLevel, NSWindow};

        let mut frame = appkit_screen(m).ok_or("Display disconnected")?.frame();
        if badge {
            frame.origin.x += (frame.size.width - 560.) / 2.;
            frame.origin.y += (frame.size.height - 170.) / 2.;
            frame.size.width = 560.;
            frame.size.height = 170.;
        }
        let ptr = window.ns_window().map_err(|e| e.to_string())?;
        // SAFETY: Tauri owns this NSWindow; the handle stays alive on the main thread.
        let native = unsafe { &*ptr.cast::<NSWindow>() };
        // Floating windows sit below the menu bar and its status items. Identification
        // badges must sit above projection windows, even when a route is resized.
        native.setLevel(NSStatusWindowLevel + if badge { 2 } else { 1 });
        native.setFrame_display(frame, true);
        native.orderFrontRegardless();
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (m, badge);
        window.show().map_err(|e| e.to_string())
    }
}

fn close(app: &AppHandle, target: &str) -> Result<(), String> {
    let removed = layout(app)?.routes.remove(target);
    destroy(app, removed)
}

fn destroy(app: &AppHandle, removed: Option<Output>) -> Result<(), String> {
    if let Some(output) = removed
        && let Some(window) = app.get_webview_window(&output.label)
    {
        let _ = window.hide();
        window.destroy().map_err(|e| e.to_string())?;
    }
    Ok(())
}

struct Observation {
    key: String,
    label: String,
    number: u64,
}

impl Layout {
    fn capture(&mut self) -> Vec<Observation> {
        self.refresh += 1;
        self.routes
            .iter()
            .map(|(key, r)| Observation {
                key: key.clone(),
                label: r.label.clone(),
                number: self.refresh,
            })
            .collect()
    }

    // Mark even an unchanged mode or failed placement as observed.
    fn observe(&mut self, o: &Observation, next: Option<DisplayMode>) -> Effect {
        let Some(r) = self.routes.get_mut(&o.key) else {
            return Effect::Skip;
        };
        if r.label != o.label || r.observed >= o.number {
            return Effect::Skip;
        }
        r.observed = o.number;
        match next {
            None => Effect::Detach(self.routes.remove(&o.key)),
            Some(mode) if mode != r.frame.mode => Effect::Resize(mode),
            _ => Effect::Skip,
        }
    }

    fn commit(&mut self, o: &Observation, mode: DisplayMode) {
        if let Some(r) = self.routes.get_mut(&o.key)
            && r.label == o.label
            && r.observed == o.number
        {
            r.frame.update_mode(mode);
        }
    }
}

enum Effect {
    Skip,
    Detach(Option<Output>),
    Resize(DisplayMode),
}

#[tauri::command]
pub async fn screens(app: AppHandle) -> Result<Vec<Screen>, String> {
    let observations = layout(&app)?.capture();
    let (operator, list) = monitors(&app)?;
    let names = names(&app, &list).await?;
    let samples = list.clone();
    let excluded = operator.clone();
    crate::presentation_ipc::on_main(&app, move |app| {
        let mut result = Ok(());
        for o in observations {
            let window = app.get_webview_window(&o.label);
            let monitor = samples
                .iter()
                .find(|m| key(m) == o.key && o.key != excluded && window.is_some());
            let effect = layout(app)?.observe(&o, monitor.map(mode));
            let applied = match effect {
                Effect::Skip => continue,
                Effect::Detach(output) => destroy(app, output),
                Effect::Resize(next) => {
                    let window = window.unwrap();
                    let m = monitor.unwrap();
                    let resize = || {
                        #[cfg(not(target_os = "macos"))]
                        window.set_size(*m.size()).map_err(|e| e.to_string())?;
                        place(&window, m, false)
                    };
                    let placed = resize();
                    if placed.is_ok() {
                        layout(app)?.commit(&o, next);
                    }
                    placed
                }
            };
            result = result.and(applied);
        }
        result
    })
    .await?;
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
                    canvas: route.map(|r| r.frame.mode.canvas()),
                    confirmed: route.is_some_and(|r| {
                        r.frame
                            .acknowledged
                            .as_ref()
                            .is_some_and(|ack| match r.role {
                                Role::Live => *ack == live,
                                Role::Preview => *ack == preview,
                            })
                    }),
                    acknowledged_revision: route.and_then(|route| route.frame.acknowledged.clone()),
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

pub async fn route(app: AppHandle, command: Routing) -> Result<(), String> {
    match command {
        Routing::Preview { .. } => unreachable!("handled at admission"),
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
                    frame: FrameState::new(mode(m)),
                    observed: 0,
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
    Ok(())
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
    crate::wire::checked(route.frame.frame(frame, shown.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::Session;

    use crate::contracts::CanvasSize;
    const FIRST: DisplayMode = DisplayMode {
        width: 2400,
        height: 1800,
        scale: 2.0,
    };

    #[test]
    fn canvas_matches_native_conversion() {
        for scale in [1., 1.25, 1.5, 2., 2.75, 3.] {
            for width in [0, 1, 3, 2001, 2400] {
                let physical = tauri::PhysicalSize::new(width, 1u32);
                let logical = physical.to_logical::<f64>(scale);
                let canvas = DisplayMode {
                    width,
                    height: 1,
                    scale,
                }
                .canvas();
                assert_eq!(canvas.width, (logical.width.round() as u32).max(1));
                assert_eq!(canvas.height, 1);
            }
        }
    }

    #[test]
    fn newer_observations_win_before_placement_even_on_failure_or_no_change() {
        let equal = DisplayMode {
            width: 1200,
            height: 900,
            scale: 1.,
        };
        for (next, fail) in [(equal, false), (FIRST, false), (equal, true)] {
            let mut map = Layout::default();
            map.routes.insert(
                "screen".into(),
                Output {
                    label: "one".into(),
                    role: Role::Live,
                    observed: 0,
                    frame: FrameState::new(FIRST),
                },
            );
            let session = Session::default();
            let mut placements = Vec::new();
            let a = map.capture().pop().unwrap();
            let b = map.capture().pop().unwrap();
            let frame = &mut map.routes.get_mut("screen").unwrap().frame;
            let first = "0:0:1200x900";
            assert!(frame.frame(session.audience(), Some(first)).is_none());
            if let Effect::Resize(m) = map.observe(&b, Some(next)) {
                placements.push(m);
                if !fail {
                    map.commit(&b, m);
                }
            }
            let frame = &mut map.routes.get_mut("screen").unwrap().frame;
            let token = if fail || next == FIRST {
                first
            } else {
                "0:1:1200x900"
            };
            assert!(frame.frame(session.audience(), Some(token)).is_none());
            assert!(matches!(
                map.observe(&a, Some(DisplayMode { scale: 1., ..FIRST })),
                Effect::Skip
            ));
            assert!(matches!(map.observe(&a, None), Effect::Skip));
            assert_eq!(placements.len(), usize::from(next != FIRST));
            let frame = &mut map.routes.get_mut("screen").unwrap().frame;
            assert_eq!(frame.acknowledged.as_deref(), Some("0"));
            assert_eq!(frame.frame(session.audience(), None).unwrap().token, token);
            if fail {
                let retry = map.capture().pop().unwrap();
                assert!(matches!(map.observe(&retry, Some(next)), Effect::Resize(_)));
                map.commit(&retry, next);
            }
            let c = map.capture().pop().unwrap();
            let scaled = DisplayMode { scale: 1.5, ..next };
            assert!(matches!(map.observe(&c, Some(scaled)), Effect::Resize(_)));
            map.routes.get_mut("screen").unwrap().label = "two".into();
            map.commit(&c, scaled);
            assert_eq!(map.routes["screen"].frame.mode, next);
            assert!(matches!(map.observe(&c, None), Effect::Skip));
        }
    }

    #[test]
    fn a_mode_change_reissues_the_same_slide_with_new_canvas_dimensions() {
        let mut output = FrameState::new(FIRST);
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
            width: 3200,
            height: 1800,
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
            width: 2400,
            height: 1800,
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
        let mut output = FrameState::new(FIRST);
        let mut session = Session::default();
        let before = output.frame(session.preview_frame(), None).unwrap();
        let mut live = FrameState::new(FIRST);
        assert!(
            live.frame(session.audience(), Some(&before.token))
                .is_none()
        );
        assert!(output.acknowledged.is_none());
        assert!(
            output
                .frame(session.preview_frame(), Some(&before.token))
                .is_none()
        );
        session
            .edit(crate::contracts::QueueEdit::Remove { entry: 1 })
            .unwrap();
        let cleared = output
            .frame(session.preview_frame(), Some(&before.token))
            .unwrap();
        assert!(cleared.snapshot.blackout && cleared.snapshot.slide.text.is_empty());
        assert_ne!(cleared.snapshot.revision, output.acknowledged.unwrap());
        assert_eq!(live.acknowledged, Some(session.audience().revision));
        assert_eq!(session.audience().revision, "0");
        assert!(!session.audience().blackout);
    }
}
