use super::{export, run_access, song_id};
use std::path::PathBuf;
use tauri::{AppHandle, async_runtime};
use tauri_plugin_dialog::DialogExt;

async fn destination(app: &AppHandle, name: &str) -> Result<Option<PathBuf>, String> {
    let (send, mut receive) = async_runtime::channel(1);
    app.dialog()
        .file()
        .set_file_name(name)
        .save_file(move |path| {
            let _ = send.try_send(path);
        });
    local_path(receive.recv().await.flatten())
}

fn local_path(selection: Option<tauri_plugin_dialog::FilePath>) -> Result<Option<PathBuf>, String> {
    selection
        .map(|path| path.into_path().map_err(|error| error.to_string()))
        .transpose()
}

fn name(id: Option<i64>) -> String {
    match id {
        Some(id) => format!("PsalmOpen-song-{id}.json"),
        None => "PsalmOpen-library-backup.sqlite".into(),
    }
}

async fn save(
    selection: Option<PathBuf>,
    write: impl AsyncFnOnce(PathBuf) -> Result<(), String>,
) -> Result<bool, String> {
    let Some(path) = selection else {
        return Ok(false);
    };
    write(path).await?;
    Ok(true)
}

async fn choose(app: AppHandle, id: Option<i64>) -> Result<bool, String> {
    let selection = destination(&app, &name(id)).await?;
    save(selection, async move |path| {
        run_access(app, move |library| {
            library.access(|state| export::write(state, id, &path))
        })
        .await
    })
    .await
}

#[tauri::command]
pub async fn export_song(app: AppHandle, id: String) -> Result<bool, String> {
    choose(app, Some(song_id(&id)?)).await
}

#[tauri::command]
pub async fn backup_library(app: AppHandle) -> Result<bool, String> {
    choose(app, None).await
}

#[test]
fn selection_precedes_access() {
    assert_eq!(name(Some(song_id("002").unwrap())), "PsalmOpen-song-2.json");
    assert!(song_id("bad").is_err());
    assert_eq!(name(None), "PsalmOpen-library-backup.sqlite");
    assert!(
        local_path(Some(tauri_plugin_dialog::FilePath::Url(
            "https://example.org/".parse().unwrap()
        )))
        .is_err()
    );
    async_runtime::block_on(async {
        assert_eq!(
            save(local_path(None).unwrap(), async |_| panic!()).await,
            Ok(false)
        );
        assert_eq!(
            save(Some("path".into()), async |_| Err("failed".into())).await,
            Err("failed".into())
        );
        assert_eq!(save(Some("path".into()), async |_| Ok(())).await, Ok(true));
    });
}
