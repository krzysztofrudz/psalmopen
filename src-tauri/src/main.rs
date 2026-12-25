#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod contracts;

use contracts::AppInfo;
use tauri::{Emitter, WebviewWindow, WebviewWindowBuilder};

#[tauri::command]
fn get_app_info(window: WebviewWindow) -> Result<AppInfo, String> {
    use tauri::Manager;
    let package = window.app_handle().package_info();
    let info = AppInfo::new(&package.name, package.version.to_string());
    notify(info, |event| {
        window
            .emit_to("main", event, ())
            .map_err(|error| error.to_string())
    })
}

fn notify(info: AppInfo, emit: impl FnOnce(&str) -> Result<(), String>) -> Result<AppInfo, String> {
    emit("app-info-requested")?;
    Ok(info)
}

fn local_page(url: &tauri::Url) -> bool {
    let origin = if cfg!(dev) {
        "http://127.0.0.1:1420"
    } else if cfg!(windows) {
        "http://tauri.localhost"
    } else {
        "tauri://localhost"
    };
    matches!(url.as_str().strip_prefix(origin), Some("/" | "/index.html"))
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
                .on_navigation(local_page)
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_app_info])
        .run(tauri::generate_context!())
        .expect("failed to run PsalmOpen");
}

#[test]
fn delivers_one_notification_or_reports_failure() {
    let info = || AppInfo::new("PsalmOpen", "1.2.3".into());
    let mut events = Vec::new();
    assert!(
        notify(info(), |event| {
            events.push(event.to_owned());
            Ok(())
        })
        .is_ok()
    );
    assert_eq!(events, ["app-info-requested"]);
    assert_eq!(
        notify(info(), |_| Err("offline".into())).err().as_deref(),
        Some("offline")
    );
}

#[test]
fn blocks_external_navigation() {
    for url in [
        "https://example.org/",
        "http://tauri.localhost.example.org/",
        "tauri://localhost/other",
        "file:///etc/hosts",
        "http://127.0.0.1:1421/",
    ] {
        assert!(!local_page(&url.parse().unwrap()));
    }
}
