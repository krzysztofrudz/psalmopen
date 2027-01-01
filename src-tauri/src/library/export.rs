use super::{OpenLibrary, run_access, song_id};
use rusqlite::{
    Connection,
    backup::{Backup, StepResult},
};
use std::{
    fs::{self, File},
    io::{self, BufWriter, Read, Write},
    path::{Path, PathBuf},
};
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
    receive
        .recv()
        .await
        .flatten()
        .map(|path| path.into_path().map_err(|error| error.to_string()))
        .transpose()
}

fn write_new(path: &Path, work: impl FnOnce(File) -> Result<(), String>) -> Result<(), String> {
    let file = File::create_new(path).map_err(|error| error.to_string())?;
    let result = work(file);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

fn readable(state: &OpenLibrary) -> Result<(&Connection, bool), String> {
    match state {
        OpenLibrary::Ready(db) => Ok((db, false)),
        OpenLibrary::Recovery { db: Some(db), .. } => Ok((db, true)),
        OpenLibrary::Recovery { .. } => Err("Cannot read library".into()),
    }
}

#[tauri::command]
pub async fn export_song(app: AppHandle, id: String) -> Result<bool, String> {
    let id = song_id(&id)?;
    let Some(path) = destination(&app, &format!("PsalmOpen-song-{id}.json")).await? else {
        return Ok(false);
    };
    run_access(app, move |library| {
        library.access(|state| {
            let (db, recovery) = readable(state)?;
            write_new(&path, |file| {
                let mut output = BufWriter::new(file);
                original(db, id, recovery, &mut output)?;
                output.flush().map_err(|error| error.to_string())
            })?;
            Ok(true)
        })
    })
    .await
}

#[tauri::command]
pub async fn backup_library(app: AppHandle) -> Result<bool, String> {
    let Some(path) = destination(&app, "PsalmOpen-library-backup.sqlite").await? else {
        return Ok(false);
    };
    run_access(app, move |library| {
        library.access(|state| {
            let (db, _) = readable(state)?;
            backup(db, &path)?;
            Ok(true)
        })
    })
    .await
}

pub(super) fn backup(db: &Connection, path: &Path) -> Result<(), String> {
    write_new(path, |file| {
        drop(file);
        let mut destination = Connection::open(path).map_err(|error| error.to_string())?;
        let backup = Backup::new(db, &mut destination).map_err(|error| error.to_string())?;
        loop {
            match backup.step(64).map_err(|error| error.to_string())? {
                StepResult::Done => return Ok(()),
                StepResult::More => {}
                _ => return Err("Database is busy; retry the backup".into()),
            }
        }
    })
}

pub(super) fn original(
    db: &Connection,
    id: i64,
    recovery: bool,
    output: &mut impl Write,
) -> Result<(), String> {
    let state: String = db
        .query_row(
            if recovery {
                "SELECT 'legacy_review' FROM songs WHERE id=?"
            } else {
                "SELECT state FROM song_data WHERE id=?"
            },
            [id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    match state.as_str() {
        "order_review" => {
            let mut original = db
                .blob_open("main", "song_data", "source_fragment", id, true)
                .map_err(|error| error.to_string())?;
            io::copy(&mut original, output).map_err(|error| error.to_string())?;
            Ok(())
        }
        "legacy_review" => legacy(db, id, output),
        _ => Err("No review original to export".into()),
    }
}

fn legacy(db: &Connection, id: i64, output: &mut impl Write) -> Result<(), String> {
    // Hex preserves the original bytes even for malformed UTF-8 or legacy BLOB values.
    // SQLite's incremental BLOB reader also supports TEXT and never loads entire columns.
    const FIELDS: [&str; 9] = [
        "book",
        "source_key",
        "title",
        "number",
        "author",
        "composer",
        "copyright",
        "ccli",
        "verses",
    ];
    let write = |error: io::Error| error.to_string();
    writeln!(output, "{{\"format\":\"psalmopen-legacy-row-v1\",\"id\":\"{id}\",\"encoding\":\"hex\",\"fields\":{{")
        .map_err(write)?;
    for (index, field) in FIELDS.into_iter().enumerate() {
        let kind: String = db
            .query_row(
                &format!("SELECT typeof({field}) FROM songs WHERE id=?"),
                [id],
                |row| row.get(0),
            )
            .map_err(|error| error.to_string())?;
        if index != 0 {
            writeln!(output, ",").map_err(write)?;
        }
        write!(output, "\"{field}\":{{\"type\":\"{kind}\",\"bytes\":\"").map_err(write)?;
        let mut blob = db
            .blob_open("main", "songs", field, id, true)
            .map_err(|e| e.to_string())?;
        hex(&mut blob, output).map_err(write)?;
        write!(output, "\"}}").map_err(write)?;
    }
    writeln!(output, "}}}}").map_err(write)
}

fn hex(source: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut buffer = [0; 8192];
    let mut encoded = [0; 16384];
    loop {
        let size = source.read(&mut buffer)?;
        if size == 0 {
            return Ok(());
        }
        for (pair, byte) in encoded
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(&buffer[..size])
        {
            pair[0] = DIGITS[(byte >> 4) as usize];
            pair[1] = DIGITS[(byte & 15) as usize];
        }
        output.write_all(&encoded[..size * 2])?;
    }
}
