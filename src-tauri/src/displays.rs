use crate::{
    contracts::{AudienceSnapshot, Role, Routing, Screen},
    local_page,
    presentation_ipc::desktop,
};
use std::{collections::HashMap, sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager, Monitor, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

struct Output {
    role: Role,
    label: String,
    acknowledged: Option<String>,
}

#[derive(Default)]
struct Layout {
    routes: HashMap<String, Output>,
    preview: Option<u32>,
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
    format!("{:?}:{:?}:{:?}", m.name(), m.position(), m.size())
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
            let native = unsafe { &*ptr.cast::<objc2_app_kit::NSWindow>() };
            native.setFrame_display(frame, true);
            Ok(())
        })
        .await?;
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (m, badge);
    window.show().map_err(|e| e.to_string())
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
    let live = desktop(&app)?.session.audience().revision;
    let map = layout(&app)?;
    Ok(list
        .iter()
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
                confirmed: route.is_some_and(|r| {
                    r.acknowledged.as_ref().is_some_and(|ack| match r.role {
                        Role::Live => *ack == live,
                        Role::Preview => Some(ack) == map.preview.map(|id| id.to_string()).as_ref(),
                    })
                }),
            }
        })
        .collect())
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
pub async fn route(app: AppHandle, command: Routing) -> Result<(), String> {
    match command {
        Routing::Preview { id } => {
            desktop(&app)?.session.index(id)?;
            layout(&app)?.preview = Some(id);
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
) -> Result<Option<AudienceSnapshot>, String> {
    let app = window.app_handle();
    let mut map = layout(app)?;
    let preview = map.preview;
    let Some(route) = map.routes.values_mut().find(|r| r.label == window.label()) else {
        return Ok(None);
    };
    let state = desktop(app)?;
    let frame = match route.role {
        Role::Live => state.session.audience(),
        Role::Preview => {
            let Some(id) = preview else {
                return Ok(None);
            };
            AudienceSnapshot {
                revision: id.to_string(),
                slide: state.session.deck()[state.session.index(id)?].clone(),
                blackout: false,
            }
        }
    };
    if shown.as_ref() == Some(&frame.revision) {
        route.acknowledged = shown;
        Ok(None)
    } else {
        Ok(Some(frame))
    }
}
