fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "get_app_info",
        "operator_bootstrap",
        "operator_snapshot",
        "presentation_action",
        "set_virtual_output",
        "focus_audience",
        "audience_snapshot",
        "audience_ready",
        "enqueue_song",
        "edit_queue",
        "preview_text",
        "song_text",
        "screens",
        "route",
        "output_frame",
        "import_songbook",
        "save_song",
        "search_songs",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to configure desktop permissions");
}
