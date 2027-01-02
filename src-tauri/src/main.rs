#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod contracts;
mod displays;
mod library;
use psalmopen::limits;
mod presentation;
mod presentation_ipc;
mod projection_frame;
mod wire;

use contracts::AppInfo;
use tauri::{Emitter, Manager, WebviewWindow, WebviewWindowBuilder};

#[tauri::command]
fn get_app_info(window: WebviewWindow) -> Result<AppInfo, String> {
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
    let start_with_audience = std::env::args_os().any(|arg| arg == "--virtual-audience");
    let commands: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![
        get_app_info,
        presentation_ipc::operator_bootstrap,
        presentation_ipc::slide_page,
        presentation_ipc::operator_snapshot,
        presentation_ipc::set_virtual_output,
        presentation_ipc::focus_audience,
        presentation_ipc::audience_snapshot,
        presentation_ipc::audience_ready,
        presentation_ipc::enqueue_song,
        presentation_ipc::edit_queue,
        presentation_ipc::preview_text,
        library::song_text,
        library::prepare_song,
        displays::screens,
        displays::output_frame,
        library::import_songbook,
        library::pending_songbook,
        library::import_details,
        library::inspect_import_song,
        library::finish_songbook,
        library::retry_library,
        library::rebuild_library_index,
        library::inspect_song,
        library::copy_review_song,
        library::export_ipc::export_song,
        library::export_ipc::backup_library,
        library::save_song,
        library::search_songs,
    ];
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(presentation_ipc::Presentation::default())
        .manage(displays::Map::default())
        .setup(move |app| {
            app.manage(library::Library::new(
                app.path().app_data_dir()?.join("song-library.sqlite"),
            ));
            WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
                .on_navigation(local_page)
                .build()?;
            if start_with_audience {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(error) = presentation_ipc::set_virtual_output(handle, true).await {
                        eprintln!("Could not start virtual output: {error}");
                    }
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        .invoke_handler(move |invoke| match invoke.message.command() {
            "presentation_action" => presentation_ipc::dispatch_presentation_action(invoke),
            "route" => presentation_ipc::dispatch_route(invoke),
            _ => commands(invoke),
        })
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
