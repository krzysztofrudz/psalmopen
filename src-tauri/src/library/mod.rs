mod adapt;
mod export;
pub(crate) mod export_ipc;
mod import;
mod inline;
mod store;
#[cfg(test)]
mod tests_playback;
#[cfg(test)]
mod tests_v2;

use crate::contracts::{
    ImportItem, ImportPreview, ImportSummary, IncomingSong, LibraryRecovery, SongInspection,
    SongMatch, SongReview, SongSearchPage,
};
use crate::limits;
use crate::presentation::{SECTION_BREAK, draft_title, text_sections};
use psalmopen::song::{ErrorKind, OriginFormat};
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, TransactionBehavior, params, params_from_iter,
    types::Value,
};
use std::{path::PathBuf, sync::Mutex};
use store::{SongData, initialize, no_stroke};
use tauri::{AppHandle, Manager, async_runtime};

const PAGE_SIZE: usize = 50;
const IMPORT_PAGE_SIZE: u32 = 12;
const PERSONAL_BOOK: &str = "PsalmOpen · Własne pieśni";

#[cfg(test)]
fn manual_song(
    title: &str,
    lyrics: &str,
    split_on_blank_lines: bool,
) -> Result<import::Import, String> {
    let title = limits::title(title)?;
    let verses = text_sections(lyrics, split_on_blank_lines)?;
    Ok(import::Import {
        book: PERSONAL_BOOK.into(),
        songs: vec![import::Song::flat(title, verses)],
        personal: true,
        invalid: 0,
        order_rejected: 0,
        order_issue: None,
        unmapped: 0,
        warnings: Vec::new(),
    })
}

pub struct Library {
    path: PathBuf,
    connection: Mutex<Option<OpenLibrary>>,
    pending: Mutex<PendingImport>,
}

enum OpenLibrary {
    Ready(Connection),
    Recovery {
        db: Option<Connection>,
        notice: LibraryRecovery,
    },
}

#[derive(Default)]
struct PendingImport {
    serial: u64,
    batch: Option<import::Import>,
}

impl Library {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            connection: Mutex::new(None),
            pending: Mutex::new(PendingImport::default()),
        }
    }

    fn with_db<T>(
        &self,
        action: impl FnOnce(&mut Connection) -> Result<T, String>,
    ) -> Result<T, String> {
        self.access(|library| match library {
            OpenLibrary::Ready(db) => action(db),
            OpenLibrary::Recovery { .. } => Err("library-read-only".into()),
        })
    }

    fn access<T>(
        &self,
        action: impl FnOnce(&mut OpenLibrary) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut connection = self.connection.lock().map_err(|error| error.to_string())?;
        action(connection.get_or_insert_with(|| self.open()))
    }

    fn open(&self) -> OpenLibrary {
        let attempt = || -> Result<Connection, String> {
            std::fs::create_dir_all(self.path.parent().ok_or("Missing library directory")?)
                .map_err(|e| e.to_string())?;
            let db = Connection::open(&self.path).map_err(|e| e.to_string())?;
            initialize(&db).map_err(|e| e.to_string())?;
            Ok(db)
        };
        match attempt() {
            Ok(db) => OpenLibrary::Ready(db),
            Err(error) => {
                let readonly =
                    Connection::open_with_flags(&self.path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                        .and_then(|db| {
                            if store::version(&db)? != 1 {
                                return Err(rusqlite::Error::InvalidQuery);
                            }
                            db.query_row("SELECT id FROM songs LIMIT 1", [], |row| {
                                row.get::<_, i64>(0)
                            })
                            .optional()?;
                            store::register_recovery_fold(&db)?;
                            Ok(db)
                        });
                let detail = match &readonly {
                    Ok(_) => error,
                    Err(read_error) => format!("{error}; read-only open failed: {read_error}"),
                };
                let db = readonly.ok();
                let notice = LibraryRecovery {
                    path: self.path.display().to_string(),
                    detail,
                    readable: db.is_some(),
                };
                OpenLibrary::Recovery { db, notice }
            }
        }
    }

    fn retry(&self) -> Result<(), String> {
        let mut connection = self.connection.lock().map_err(|error| error.to_string())?;
        if matches!(&*connection, Some(OpenLibrary::Recovery { .. })) {
            *connection = None;
            *connection = Some(self.open());
        }
        Ok(())
    }

    fn stage(&self, source: &str) -> Result<ImportPreview, String> {
        let mut pending = self.pending.lock().map_err(|error| error.to_string())?;
        if pending.batch.is_some() {
            return Err("An import is already staged".into());
        }
        let mut batch = import::parse(source)?;
        if batch.book == PERSONAL_BOOK {
            return Err("The personal songbook name is reserved".into());
        }
        let mut fatal = None;
        batch.songs.retain(|row| {
            if row.review.is_some() {
                return true;
            }
            match adapt::canonical(&batch.book, row, OriginFormat::VideoPsalm) {
                Ok(_) => true,
                Err(error) => {
                    if error.kind == ErrorKind::Allocation {
                        fatal = Some(error.to_string());
                    } else {
                        batch.invalid += 1;
                    }
                    false
                }
            }
        });
        if let Some(error) = fatal {
            return Err(error);
        }
        pending.serial = pending
            .serial
            .checked_add(1)
            .ok_or("Import token limit reached")?;
        pending.batch = Some(batch);
        let preview = self.import_preview(&pending, pending.serial, 0);
        if preview.is_err() {
            pending.batch = None;
        }
        preview
    }

    fn finish(
        &self,
        token: u64,
        keep_review: Option<bool>,
    ) -> Result<Option<ImportSummary>, String> {
        let mut pending = self.pending.lock().map_err(|error| error.to_string())?;
        let batch = pending.get(token)?;
        let summary = if let Some(keep) = keep_review {
            Some(self.with_db(|db| commit_import(db, batch, keep))?)
        } else {
            None
        };
        pending.batch = None;
        Ok(summary)
    }

    fn pending_preview(&self) -> Result<Option<ImportPreview>, String> {
        let pending = self.pending.lock().map_err(|error| error.to_string())?;
        pending
            .batch
            .as_ref()
            .map(|_| self.import_preview(&pending, pending.serial, 0))
            .transpose()
    }

    fn import_preview(
        &self,
        pending: &PendingImport,
        token: u64,
        offset: u32,
    ) -> Result<ImportPreview, String> {
        let connection = self.connection.lock().map_err(|error| error.to_string())?;
        // A preview must not initialize or migrate the database: cancellation writes nothing.
        let ready = match connection.as_ref() {
            Some(OpenLibrary::Ready(db)) => Some(db),
            _ => None,
        };
        pending.preview(token, offset, ready)
    }

    fn inspect_incoming(&self, token: u64, index: u32) -> Result<IncomingSong, String> {
        let pending = self.pending.lock().map_err(|error| error.to_string())?;
        let batch = pending.get(token)?;
        let song = batch
            .songs
            .get(index as usize)
            .ok_or("Unknown staged song")?;
        let connection = self.connection.lock().map_err(|error| error.to_string())?;
        let existing = match connection.as_ref() {
            Some(OpenLibrary::Ready(db)) => {
                store::source_match(db, &batch.book, song).map_err(|error| error.to_string())?
            }
            Some(OpenLibrary::Recovery { .. }) => None,
            None if self.path.is_file() => {
                // Inspecting a staged row must not create or migrate a library.
                let db = Connection::open_with_flags(&self.path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .map_err(|error| error.to_string())?;
                if store::version(&db).map_err(|error| error.to_string())? == store::VERSION
                    && store::has_song_data(&db).map_err(|error| error.to_string())?
                {
                    store::source_match(&db, &batch.book, song)
                        .map_err(|error| error.to_string())?
                } else {
                    None
                }
            }
            None => None,
        };
        let (existing_id, existing_review, identity_conflict) = existing
            .map_or((None, false, false), |(id, review, conflict)| {
                (Some(id.to_string()), review, conflict)
            });
        crate::wire::checked(IncomingSong {
            parts: song.verses.iter().map(|part| inline::plain(part)).collect(),
            review: song
                .review
                .as_ref()
                .map(|review| review.staged_review(song.source_index)),
            existing_id,
            existing_review,
            identity_conflict,
        })
    }
}

impl PendingImport {
    fn get(&self, token: u64) -> Result<&import::Import, String> {
        self.batch
            .as_ref()
            .filter(|_| token == self.serial)
            .ok_or_else(|| "Import is no longer staged".into())
    }

    fn preview(
        &self,
        token: u64,
        offset: u32,
        db: Option<&Connection>,
    ) -> Result<ImportPreview, String> {
        let batch = self.get(token)?;
        let review = batch.order_rejected;
        let items: Vec<_> = batch
            .songs
            .iter()
            .enumerate()
            .skip(offset as usize)
            .take(IMPORT_PAGE_SIZE as usize)
            .map(|(index, row)| {
                let identity_conflict = if let Some(db) = db
                    && row.legacy_key.is_some()
                {
                    store::source_match(db, &batch.book, row)?
                        .is_some_and(|(_, _, conflict)| conflict)
                } else {
                    false
                };
                Ok(ImportItem {
                    index: index as u32,
                    source_index: row.source_index,
                    title: row.title.clone(),
                    review: row
                        .review
                        .as_ref()
                        .map(|review| review.staged_review(row.source_index)),
                    identity_conflict,
                })
            })
            .collect::<rusqlite::Result<_>>()
            .map_err(|error| error.to_string())?;
        let next = offset as usize + items.len();
        crate::wire::checked(ImportPreview {
            token: token.to_string(),
            ready: batch.songs.len() as u32 - review,
            review,
            invalid: batch.invalid,
            unmapped: batch.unmapped,
            details: batch.warnings.clone(),
            items,
            previous_offset: (offset > 0).then(|| offset.saturating_sub(IMPORT_PAGE_SIZE)),
            next_offset: (next < batch.songs.len()).then_some(next as u32),
        })
    }
}

#[cfg(test)]
fn import_into(db: &mut Connection, data: import::Import) -> Result<ImportSummary, String> {
    commit_import(db, &data, true)
}

fn commit_import(
    db: &mut Connection,
    data: &import::Import,
    keep_review: bool,
) -> Result<ImportSummary, String> {
    if !data.personal && data.book == PERSONAL_BOOK {
        return Err("The personal songbook name is reserved".into());
    }
    let mut summary = ImportSummary {
        invalid: data.invalid,
        unmapped: data.unmapped,
        order_rejected: data.order_rejected,
        order_issue: data.order_issue.clone(),
        ..Default::default()
    };
    if data.songs.is_empty() {
        return Ok(summary);
    }
    let transaction = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|error| error.to_string())?;
    {
        let mut insert = transaction.prepare(
            "INSERT INTO songs (book,source_key,title,number,author,composer,copyright,ccli,verses)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT (book, source_key) DO NOTHING",
        ).map_err(|error| error.to_string())?;
        for song in &data.songs {
            if let Some((_, _, ambiguous)) = store::source_match(&transaction, &data.book, song)
                .map_err(|error| error.to_string())?
            {
                if ambiguous {
                    summary.identity_conflicts += 1;
                } else {
                    summary.duplicates += 1;
                }
                continue;
            }
            let (record, lyrics, verses) = if let Some(review) = &song.review {
                if !keep_review {
                    summary.skipped_review += 1;
                    continue;
                }
                (
                    SongData::OrderReview(review),
                    song.verses.join("\n"),
                    serde_json::to_string(&song.verses).map_err(|e| e.to_string())?,
                )
            } else {
                let format = if data.personal {
                    OriginFormat::Personal
                } else {
                    OriginFormat::VideoPsalm
                };
                let canonical = match adapt::canonical(&data.book, song, format) {
                    Ok(song) => song,
                    Err(error) if error.kind != ErrorKind::Allocation => {
                        summary.invalid += 1;
                        if summary.order_issue.is_none() {
                            summary.order_issue = Some(error.to_string());
                        }
                        continue;
                    }
                    Err(error) => return Err(error.to_string()),
                };
                let payload =
                    serde_json::to_string(canonical.payload()).map_err(|e| e.to_string())?;
                (
                    SongData::Ready(payload),
                    canonical.lyrics_for_index(),
                    "[]".into(),
                )
            };
            let ready = matches!(record, SongData::Ready(_));
            let added = insert
                .execute(params![
                    data.book,
                    song.key,
                    song.title,
                    song.number,
                    song.author,
                    song.composer,
                    song.copyright,
                    song.ccli,
                    verses,
                ])
                .map_err(|error| error.to_string())?;
            if added == 0 {
                summary.duplicates += 1;
                continue;
            }
            let id = transaction.last_insert_rowid();
            record
                .insert(&transaction, id)
                .map_err(|error| error.to_string())?;
            store::index(
                &transaction,
                id,
                &song.title,
                &song.number,
                &format!("{} {}", song.author, song.composer),
                &lyrics,
            )
            .map_err(|error| error.to_string())?;
            if ready {
                summary.imported += 1;
            } else {
                summary.retained_for_review += 1;
            }
        }
    }
    transaction.commit().map_err(|error| error.to_string())?;
    Ok(summary)
}

#[cfg(test)]
fn search(db: &Connection, query: &str, offset: u32) -> Result<SongSearchPage, String> {
    search_rows(db, query, offset, None, false, true)
}

fn search_rows(
    db: &Connection,
    query: &str,
    offset: u32,
    recovery: Option<&LibraryRecovery>,
    review_only: bool,
    fts: bool,
) -> Result<SongSearchPage, String> {
    let text: String = query.chars().take(128).collect();
    let filter = no_stroke(&text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|term| !term.is_empty())
        .take(8)
        .map(|term| format!("\"{term}\"*"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut args = Vec::new();
    let cap = limits::METADATA_BYTES;
    let metadata_fits = format!(
        "(octet_length(s.book) + octet_length(s.number) + octet_length(s.author)) <= {cap}"
    );
    let (status, data_join) = if recovery.is_some() {
        ("'legacy_review','recoveryReadOnly',''", "")
    } else {
        ("d.state,d.reason,d.field", "JOIN song_data d ON d.id=s.id")
    };
    let columns = format!(
        "s.id,
        CASE WHEN octet_length(s.title) <= {cap} THEN s.title END AS bounded_title,
        CASE WHEN {metadata_fits} THEN s.book ELSE '[Metadata exceeds limit]' END,
        CASE WHEN {metadata_fits} THEN s.number ELSE '' END,
        CASE WHEN {metadata_fits} THEN s.author ELSE '' END, {status}"
    );
    let filter_state = if review_only && recovery.is_none() {
        "d.state <> 'ready'"
    } else {
        "1"
    };
    let sql = if filter.is_empty() {
        format!(
            "SELECT {columns} FROM songs s {data_join} WHERE {filter_state} ORDER BY bounded_title COLLATE NOCASE, s.id LIMIT ? OFFSET ?"
        )
    } else if fts {
        args.push(Value::Text(filter));
        format!(
            "SELECT {columns} FROM song_search
          JOIN songs s ON s.id = song_search.rowid {data_join} WHERE {filter_state} AND song_search MATCH ?
           ORDER BY rank, s.id LIMIT ? OFFSET ?"
        )
    } else {
        args.push(Value::Text(store::recovery_fold(&text)));
        format!("SELECT {columns} FROM songs s {data_join}
            WHERE {filter_state} AND (
                instr(psalmopen_recovery_fold(CASE WHEN octet_length(s.title) <= {cap} THEN s.title END),?1) > 0
                OR instr(psalmopen_recovery_fold(CASE WHEN octet_length(s.number) <= {cap} THEN s.number END),?1) > 0
            )
            ORDER BY bounded_title COLLATE NOCASE, s.id LIMIT ? OFFSET ?")
    };
    args.extend([
        Value::Integer(PAGE_SIZE as i64 + 1),
        Value::Integer(i64::from(offset)),
    ]);
    let mut statement = db.prepare(&sql).map_err(|error| error.to_string())?;
    let rows = statement
        .query_map(params_from_iter(args), |row| {
            let text = |index| {
                row.get_ref(index)
                    .ok()
                    .and_then(|value| value.as_str().ok())
            };
            let title = text(1);
            let valid = title.and_then(|title| limits::title(title).ok());
            let title_excerpt = valid.is_none();
            let title = match valid {
                Some(title) => title.to_owned(),
                None => title
                    .map(|title| title.trim().chars().take(160).collect())
                    .filter(|excerpt: &String| !excerpt.is_empty())
                    .unwrap_or_else(|| "[Invalid legacy song title]".into()),
            };
            let state: String = row.get(5)?;
            let id: i64 = row.get(0)?;
            let (playback, preparation) = if state == "ready" {
                store::playback_options(db, id)?
            } else {
                (None, None)
            };
            Ok(SongMatch {
                id: id.to_string(),
                title,
                book: text(2).unwrap_or_default().into(),
                number: text(3).unwrap_or_default().into(),
                author: text(4).unwrap_or_default().into(),
                title_excerpt,
                playback,
                preparation,
                review: if state == "ready" {
                    None
                } else {
                    Some(SongReview {
                        state,
                        reason: row.get(6)?,
                        field: row.get(7)?,
                    })
                },
            })
        })
        .map_err(|error| error.to_string())?;
    let mut page = SongSearchPage {
        songs: Vec::new(),
        has_more: false,
        recovery: recovery.cloned(),
    };
    let header =
        crate::wire::size(&page, crate::wire::PAYLOAD).ok_or("Library notice exceeds IPC limit")?;
    let mut budget = crate::wire::PAYLOAD - header;
    for row in rows {
        let song = row.map_err(|error| error.to_string())?;
        let bytes = crate::wire::size(&song, budget.saturating_sub(1));
        if let Some(bytes) = bytes.filter(|_| page.songs.len() < PAGE_SIZE) {
            budget -= bytes + 1;
            page.songs.push(song);
        } else {
            page.has_more = true;
            break;
        }
    }
    crate::wire::checked(page)
}

async fn run<T: Send + 'static>(
    app: AppHandle,
    action: impl FnOnce(&mut Connection) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    async_runtime::spawn_blocking(move || app.state::<Library>().with_db(action))
        .await
        .map_err(|error| error.to_string())?
}

async fn run_access<T: Send + 'static>(
    app: AppHandle,
    action: impl FnOnce(&Library) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    async_runtime::spawn_blocking(move || action(&app.state::<Library>()))
        .await
        .map_err(|error| error.to_string())?
}

fn match_id(db: &Connection, id: i64) -> Result<SongMatch, String> {
    let (playback, preparation) =
        store::playback_options(db, id).map_err(|error| error.to_string())?;
    db.query_row(
        "SELECT id,title,book,number,author FROM songs WHERE id=?",
        [id],
        |row| {
            Ok(SongMatch {
                id: row.get::<_, i64>(0)?.to_string(),
                title: row.get(1)?,
                book: row.get(2)?,
                number: row.get(3)?,
                author: row.get(4)?,
                title_excerpt: false,
                review: None,
                playback,
                preparation,
            })
        },
    )
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn prepare_song(
    app: AppHandle,
    id: String,
    revision: String,
    choice: String,
) -> Result<SongMatch, String> {
    let id = song_id(&id)?;
    run(app, move |db| {
        store::prepare(db, id, &revision, &choice)?;
        match_id(db, id)
    })
    .await
}

fn save_personal(db: &mut Connection, row: import::Song) -> Result<i64, String> {
    adapt::canonical(PERSONAL_BOOK, &row, OriginFormat::Personal).map_err(|e| e.to_string())?;
    let key = row.key.clone();
    let data = import::Import {
        book: PERSONAL_BOOK.into(),
        songs: vec![row],
        personal: true,
        invalid: 0,
        order_rejected: 0,
        order_issue: None,
        unmapped: 0,
        warnings: Vec::new(),
    };
    if commit_import(db, &data, false)?.imported == 0 {
        return Err("duplicate-song".into());
    }
    db.query_row(
        "SELECT id FROM songs WHERE book=? AND source_key=?",
        params![PERSONAL_BOOK, key],
        |row| row.get(0),
    )
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn save_song(
    app: AppHandle,
    title: String,
    lyrics: String,
    split_on_blank_lines: bool,
) -> Result<SongMatch, String> {
    run(app, move |db| {
        let title = limits::title(draft_title(&title, &lyrics))?;
        let id = save_personal(
            db,
            import::Song::flat(title, text_sections(&lyrics, split_on_blank_lines)?),
        )?;
        match_id(db, id)
    })
    .await
}

#[tauri::command]
pub async fn import_songbook(
    app: AppHandle,
    source: Option<String>,
) -> Result<ImportPreview, String> {
    run_access(app, move |library| {
        library.stage(source.as_deref().unwrap_or(import::SAMPLE))
    })
    .await
}

fn import_token(token: &str) -> Result<u64, &'static str> {
    if token.len() > 20 {
        return Err("Invalid import token");
    }
    token.parse().map_err(|_| "Invalid import token")
}

#[tauri::command]
pub async fn pending_songbook(app: AppHandle) -> Result<Option<ImportPreview>, String> {
    run_access(app, Library::pending_preview).await
}

#[tauri::command]
pub async fn import_details(
    app: AppHandle,
    token: String,
    offset: u32,
) -> Result<ImportPreview, String> {
    let token = import_token(&token)?;
    run_access(app, move |library| {
        let pending = library.pending.lock().map_err(|error| error.to_string())?;
        library.import_preview(&pending, token, offset)
    })
    .await
}

#[tauri::command]
pub async fn inspect_import_song(
    app: AppHandle,
    token: String,
    index: u32,
) -> Result<IncomingSong, String> {
    let token = import_token(&token)?;
    run_access(app, move |library| library.inspect_incoming(token, index)).await
}

#[tauri::command]
pub async fn finish_songbook(
    app: AppHandle,
    token: String,
    keep_review: Option<bool>,
) -> Result<Option<ImportSummary>, String> {
    let token = import_token(&token)?;
    run_access(app, move |library| library.finish(token, keep_review)).await
}

#[tauri::command]
pub async fn retry_library(app: AppHandle) -> Result<(), String> {
    run_access(app, Library::retry).await
}

#[tauri::command]
pub async fn rebuild_library_index(app: AppHandle) -> Result<(), String> {
    run(app, |db| {
        store::rebuild(db).map_err(|error| error.to_string())
    })
    .await
}

#[tauri::command]
pub async fn inspect_song(app: AppHandle, id: String) -> Result<SongInspection, String> {
    let id = song_id(&id)?;
    run_access(app, move |library| {
        library.access(|state| {
            let (db, recovery) = match state {
                OpenLibrary::Ready(db) => (db, false),
                OpenLibrary::Recovery { db: Some(db), .. } => (db, true),
                OpenLibrary::Recovery { .. } => return Err("Cannot inspect library".into()),
            };
            let (parts, review) = store::inspection(db, id, recovery)?;
            crate::wire::checked(SongInspection { parts, review })
        })
    })
    .await
}

#[tauri::command]
pub async fn copy_review_song(
    app: AppHandle,
    id: String,
    title: String,
    order: Vec<u32>,
) -> Result<SongMatch, String> {
    let id = song_id(&id)?;
    run(app, move |db| {
        let copy = store::copy_review(db, id, &title, &order)?;
        match_id(db, copy)
    })
    .await
}

#[cfg(test)]
fn import_source(db: &mut Connection, source: &str) -> Result<ImportSummary, String> {
    import_into(db, import::parse(source)?)
}

#[tauri::command]
pub async fn search_songs(
    app: AppHandle,
    query: String,
    offset: u32,
    review_only: Option<bool>,
) -> Result<SongSearchPage, String> {
    run_access(app, move |library| {
        library.access(|state| match state {
            OpenLibrary::Ready(db) => {
                search_rows(db, &query, offset, None, review_only.unwrap_or(false), true)
            }
            OpenLibrary::Recovery { db, notice } => {
                let mut notice = notice.clone();
                if let Some(db) = db {
                    match search_rows(db, &query, offset, Some(&notice), true, true)
                        .or_else(|_| search_rows(db, &query, offset, Some(&notice), true, false))
                    {
                        Ok(page) => return Ok(page),
                        Err(error) => {
                            notice.readable = false;
                            notice
                                .detail
                                .push_str(&format!("; read-only search failed: {error}"));
                        }
                    }
                }
                crate::wire::checked(SongSearchPage {
                    songs: Vec::new(),
                    has_more: false,
                    recovery: Some(notice),
                })
            }
        })
    })
    .await
}

#[tauri::command]
pub async fn song_text(app: AppHandle, id: String) -> Result<String, String> {
    crate::wire::checked(read_song(app, id).await?.editor_text())
}

pub struct StoredSong {
    pub title: String,
    pub verses: Vec<String>,
    personal: bool,
    pub revision: String,
    pub arrangement: Option<String>,
    pub occurrences: Vec<crate::contracts::Occurrence>,
}

impl StoredSong {
    fn editor_text(&self) -> String {
        // Only personal copies have slide breaks chosen in the editor.
        let separator = if self.personal { SECTION_BREAK } else { "\n\n" };
        self.verses.join(separator)
    }
}

use store::song as stored_song;

pub async fn read_song(app: AppHandle, id: String) -> Result<StoredSong, String> {
    let id = song_id(&id)?;
    run(app, move |db| stored_song(db, id)).await
}

pub struct ReviewParts {
    pub title: String,
    pub parts: Vec<String>,
    pub missing_marker: Option<u8>,
}

fn review_parts(db: &Connection, id: i64) -> Result<ReviewParts, String> {
    let (parts, review) = store::inspection(db, id, false)?;
    if review.state != "order_review" || parts.is_empty() {
        return Err("Cannot read stored song".into());
    }
    db.query_row(
        "SELECT s.title, CASE WHEN d.reason='orderUnresolved' AND d.field='Sequence'
         AND octet_length(d.source_fragment)<=?2 THEN d.source_fragment END
         FROM songs s JOIN song_data d ON d.id=s.id
         WHERE s.id=?1 AND d.state='order_review' AND octet_length(s.title)<=?3",
        params![id, limits::FILE_BYTES as i64, limits::TITLE_BYTES as i64],
        |row| {
            Ok(ReviewParts {
                title: row.get(0)?,
                parts,
                missing_marker: row
                    .get_ref(1)?
                    .as_str()
                    .ok()
                    .and_then(import::missing_marker),
            })
        },
    )
    .map_err(|_| "Cannot read stored song".into())
}

pub async fn read_review(app: AppHandle, id: i64) -> Result<ReviewParts, String> {
    run(app, move |db| review_parts(db, id)).await
}

pub(crate) fn song_id(id: &str) -> Result<i64, &'static str> {
    // Parsing alone accepts an arbitrary number of leading zeros.
    if id.len() > 20 {
        return Err("Invalid song ID");
    }
    id.parse().map_err(|_| "Invalid song ID")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_v1_library_is_reopened_as_v2() {
        let directory =
            std::env::temp_dir().join(format!("psalmopen-migration-test-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("library.sqlite");
        {
            let db = Connection::open(&path).unwrap();
            store::initialize_v1(&db).unwrap();
            db.execute(
                "INSERT INTO songs VALUES (19,'Book','number:4','Fixture','4','','','','','[\"A\",\"A\"]')",
                [],
            ).unwrap();
        }
        let library = Library::new(path);
        let result = library.with_db(|db| {
            let version: u32 = db
                .pragma_query_value(None, "user_version", |row| row.get(0))
                .map_err(|error| error.to_string())?;
            Ok((version, stored_song(db, 19)?.verses))
        });
        drop(library);
        std::fs::remove_file(directory.join("library.sqlite")).unwrap();
        std::fs::remove_dir(directory).unwrap();
        assert_eq!(result.unwrap(), (2, vec!["A".into(), "A".into()]));
    }
    use crate::{
        contracts::{LiveOrigin, OutputStatus, PresentationAction, PreviewTarget, QueueEdit},
        presentation::Session,
    };

    fn pending(session: &mut Session, review: bool) -> crate::presentation::PendingPreview {
        let song_id = "002".to_string();
        let target = if review {
            PreviewTarget::Review { song_id, index: 0 }
        } else {
            PreviewTarget::Library { song_id, index: 0 }
        };
        let crate::presentation::PreparedPreview::Read(read) =
            session.prepare_preview(target).unwrap()
        else {
            panic!()
        };
        assert_eq!(read.id, 2);
        read
    }

    fn data(review: bool) -> crate::presentation::PreviewData {
        use crate::presentation::PreviewData;
        if review {
            PreviewData::Review(ReviewParts {
                title: "Held".into(),
                parts: vec!["A".into(), "B".into()],
                missing_marker: Some(3),
            })
        } else {
            PreviewData::Stored(fixture(&["Same", "Same"]))
        }
    }

    #[test]
    fn admission_preserves_validation_order_and_snapshot_authority() {
        use PreviewTarget::*;
        let mut s = Session::default();
        let first = pending(&mut s, true);
        assert!(
            s.prepare_preview(Review {
                song_id: "x".into(),
                index: 0
            })
            .is_err()
        );
        assert!(first.current(&s));
        for target in [
            Library {
                song_id: "x".into(),
                index: 0,
            },
            Library {
                song_id: "1".into(),
                index: 1,
            },
            Review {
                song_id: "1".into(),
                index: 1,
            },
            Queue { slide_id: 999 },
            LibraryPart {
                snapshot: "0".into(),
                index: 0,
            },
            ReviewPart {
                revision: "0".into(),
                index: 0,
            },
        ] {
            let old = pending(&mut s, false);
            assert!(s.prepare_preview(target).is_err());
            assert!(!old.current(&s));
            assert_eq!(s.preview_revision(), "0");
        }
        for (review, error, expected) in [
            (true, "held", "held"),
            (false, "read", "Cannot read stored song"),
            (false, "arrangement-required", "arrangement-required"),
        ] {
            assert_eq!(
                pending(&mut s, review)
                    .finish(&mut s, Err(error.into()))
                    .err()
                    .unwrap(),
                expected
            );
        }
        pending(&mut s, true)
            .finish(&mut s, Ok(data(true)))
            .unwrap();
        let old = s.preview_revision();
        s.prepare_preview(ReviewPart {
            revision: old.clone(),
            index: 1,
        })
        .unwrap();
        assert_eq!(s.preview_frame().slide.text, "B");
        assert!(s.prepare_preview(AcceptParts { revision: old }).is_err());
        s.prepare_preview(AcceptParts {
            revision: s.preview_revision(),
        })
        .unwrap();
        let snapshot = s.bootstrap().preview.library.unwrap().snapshot;
        s.prepare_preview(LibraryPart {
            snapshot: snapshot.clone(),
            index: 0,
        })
        .unwrap();
        pending(&mut s, false)
            .finish(&mut s, Ok(data(false)))
            .unwrap();
        assert!(
            s.prepare_preview(LibraryPart { snapshot, index: 0 })
                .is_err()
        );
    }

    #[test]
    fn superseded_preview_starts_and_completions_are_silent() {
        use std::sync::{Mutex, mpsc::channel};
        for (review, early, fail, immediate) in
            (0..16).map(|i| (i & 1 != 0, i & 2 != 0, i & 4 != 0, i & 8 != 0))
        {
            let mut s = Session::default();
            s.set_output(crate::contracts::OutputStatus::Active);
            assert!(s.acknowledge("0"));
            let before = serde_json::json!(s.operator());
            let a = pending(&mut s, review);
            let state = Mutex::new(s);
            let (go, start) = channel();
            let (started, wait) = channel();
            std::thread::scope(|scope| {
                let state = &state;
                let worker = scope.spawn(move || {
                    if !early {
                        start.recv().unwrap();
                    }
                    if !a.current(&state.lock().unwrap()) {
                        assert!(!early);
                        return Ok(None);
                    }
                    started.send(()).unwrap();
                    start.recv().unwrap();
                    a.finish(
                        &mut state.lock().unwrap(),
                        if fail {
                            Err("late".into())
                        } else {
                            Ok(data(review))
                        },
                    )
                });
                if early {
                    wait.recv().unwrap();
                }
                let expected = {
                    let mut s = state.lock().unwrap();
                    if immediate {
                        s.prepare_preview(PreviewTarget::Queue { slide_id: 2 })
                            .unwrap();
                    } else {
                        pending(&mut s, false)
                            .finish(&mut s, Ok(data(false)))
                            .unwrap();
                    }
                    assert_eq!(before, serde_json::json!(s.operator()));
                    serde_json::json!(s.bootstrap())
                };
                go.send(()).unwrap();
                assert!(worker.join().unwrap().unwrap().is_none());
                assert_eq!(
                    expected,
                    serde_json::json!(state.lock().unwrap().bootstrap())
                );
            });
        }
    }

    fn fixture(parts: &[&str]) -> StoredSong {
        StoredSong {
            title: "Test song".into(),
            verses: parts.iter().map(|text| (*text).into()).collect(),
            personal: false,
            revision: "1".into(),
            arrangement: None,
            occurrences: (0..parts.len() as u32)
                .map(|order_position| crate::contracts::Occurrence {
                    order_position,
                    slide_index: 0,
                })
                .collect(),
        }
    }

    #[test]
    fn rejects_an_oversized_legacy_title_without_modifying_the_row() {
        let db = Connection::open_in_memory().unwrap();
        store::initialize_v1(&db).unwrap();
        let original = "x".repeat(1024 * 1024);
        db.execute(
            "INSERT INTO songs VALUES (1,'Book','source',?,'','','','','','[\"Verse\"]')",
            [&original],
        )
        .unwrap();
        initialize(&db).unwrap();
        assert!(stored_song(&db, 1).is_err());
        let stored: String = db
            .query_row("SELECT title FROM songs", [], |row| row.get(0))
            .unwrap();
        assert_eq!(stored, original);
        assert_eq!(
            search(&db, "", 0).unwrap().songs[0].title,
            "[Invalid legacy song title]"
        );
    }

    #[test]
    fn oversized_legacy_verse_is_rejected() {
        let db = Connection::open_in_memory().unwrap();
        store::initialize_v1(&db).unwrap();
        let raw = format!(r#"["{}\n"]"#, "x".repeat(900 * 1024));
        db.execute(
            "INSERT INTO songs VALUES (1,'Book','source','Title','','','','','',?)",
            [raw],
        )
        .unwrap();
        initialize(&db).unwrap();
        assert!(stored_song(&db, 1).is_err());
        let (parts, review) = store::inspection(&db, 1, false).unwrap();
        assert!(parts.is_empty());
        assert_eq!(review.reason, "invalidLyrics");
    }

    #[test]
    fn legacy_queries_do_not_materialize_oversized_sqlite_values() {
        // SQLite's allocator counters are process-wide; isolate this measurement.
        const CHILD: &str = "PSALMOPEN_TEST_SQLITE_ALLOCATION";
        if std::env::var_os(CHILD).is_none() {
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "library::tests::legacy_queries_do_not_materialize_oversized_sqlite_values",
                    "--nocapture",
                ])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            return;
        }

        assert!(rusqlite::version_number() >= 3_043_000);
        let db = Connection::open_in_memory().unwrap();
        store::initialize_v1(&db).unwrap();
        db.execute(
            "INSERT INTO songs VALUES (1,'Book','source',CAST(zeroblob(8388608) AS TEXT),'','','','','','[\"Verse\"]')",
            [],
        )
        .unwrap();

        fn memory(reset: bool) -> (i64, i64) {
            let (mut current, mut peak) = (0, 0);
            // Both pointers refer to writable i64 values for the duration of the call.
            let status = unsafe {
                rusqlite::ffi::sqlite3_status64(
                    rusqlite::ffi::SQLITE_STATUS_MEMORY_USED,
                    &mut current,
                    &mut peak,
                    i32::from(reset),
                )
            };
            assert_eq!(status, rusqlite::ffi::SQLITE_OK);
            (current, peak)
        }

        let (start, _) = memory(true);
        assert_eq!(store::inspection(&db, 1, true).unwrap().0, ["Verse"]);
        let (_, read_peak) = memory(false);
        let (start_search, _) = memory(true);
        assert_eq!(
            search_rows(
                &db,
                "",
                0,
                Some(&LibraryRecovery {
                    path: String::new(),
                    detail: String::new(),
                    readable: true,
                }),
                true,
                true
            )
            .unwrap()
            .songs[0]
                .title,
            "[Invalid legacy song title]"
        );
        let (_, search_peak) = memory(false);
        eprintln!(
            "SQLite {} peak above baseline: read {} B, search {} B",
            rusqlite::version(),
            read_peak - start,
            search_peak - start_search,
        );
        assert!(
            read_peak - start < 256 * 1024,
            "legacy read allocated {} bytes",
            read_peak - start
        );
        assert!(
            search_peak - start_search < 256 * 1024,
            "legacy search allocated {} bytes",
            search_peak - start_search
        );
        for size in [1024_i64, 8 * 1024 * 1024, 16 * 1024 * 1024] {
            let db = Connection::open_in_memory().unwrap();
            store::initialize_v1(&db).unwrap();
            db.execute(
                "INSERT INTO songs VALUES (1,'Book','source',CAST(zeroblob(?) AS TEXT),'','','','','','[\"Verse\"]')",
                [size],
            ).unwrap();
            let (start, _) = memory(true);
            initialize(&db).unwrap();
            let (_, peak) = memory(false);
            eprintln!(
                "SQLite migration, {size} B title: {} B peak above baseline",
                peak - start
            );
            assert!(
                peak - start < 1024 * 1024,
                "legacy migration allocated {} bytes for {size} B title",
                peak - start
            );
            assert_eq!(store::inspection(&db, 1, false).unwrap().0, ["Verse"]);
            assert_eq!(
                db.query_row(
                    "SELECT octet_length(title) FROM songs WHERE id=1",
                    [],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
                size
            );
        }
    }

    #[test]
    fn manual_save_validates_the_trimmed_unicode_title() {
        let title = "🎵".repeat(160);
        assert!(manual_song(&format!(" {title}\n"), "Fixture", false).is_ok());
        assert!(manual_song(&format!("{title}x"), "Fixture", false).is_err());
        assert!(manual_song(" \n", "Fixture", false).is_err());
    }

    #[test]
    fn canonical_definition_text_indexes_unused_parts_without_repeating_the_chorus() {
        let draft = include_str!(
            "../../../openspec/changes/archive/2027-01-01-establish-canonical-song-model/contract/examples/orders.json"
        );
        let song = psalmopen::song::Song::parse(draft).unwrap();
        let mut db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        import_into(
            &mut db,
            manual_song(&song.payload().title, "Initial", false).unwrap(),
        )
        .unwrap();

        let lyrics = no_stroke(&song.lyrics_for_index());
        db.execute(
            "UPDATE song_search SET lyrics = ? WHERE rowid = 1",
            [&lyrics],
        )
        .unwrap();
        assert_eq!(search(&db, "poza kolejnoscia", 0).unwrap().songs[0].id, "1");
        assert_eq!(lyrics.matches("Refren").count(), 1);
        assert_eq!(
            song.resolve(None)
                .unwrap()
                .occurrences
                .iter()
                .filter(|slide| slide.text == "Refren")
                .count(),
            2
        );
    }

    #[test]
    fn new_imports_index_omitted_definitions_and_each_refrain_once() {
        let mut db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        let source = r#"{"Text":"Book","Songs":[{
            "Text":"Fixture", "VerseOrder":["C","C"],
            "Verses":[{"ID":"C","Text":"Refren"},{"ID":"V","Text":"Żółć"}]
        }]}"#;
        assert_eq!(import_source(&mut db, source).unwrap().imported, 1);
        assert_eq!(stored_song(&db, 1).unwrap().verses, ["Refren", "Refren"]);
        let hits = search(&db, "zolc", 0).unwrap();
        assert_eq!(hits.songs.len(), 1);
        assert_eq!(hits.songs[0].id, "1");
        let lyrics: String = db
            .query_row(
                "SELECT lyrics FROM song_search WHERE rowid = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(lyrics.matches("Refren").count(), 1);
    }

    #[test]
    fn bounds_requested_ids_before_they_can_enter_preview_or_live_responses() {
        assert_eq!(song_id(&i64::MIN.to_string()), Ok(i64::MIN));
        assert_eq!(
            song_id(&format!("{}1", "0".repeat(20))),
            Err("Invalid song ID")
        );
    }

    #[test]
    fn imported_and_personal_parts_are_identical_in_preview_queue_and_playback() {
        let mut db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        import_into(&mut db, import::parse(import::SAMPLE).unwrap()).unwrap();
        import_into(
            &mut db,
            manual_song("Personal fixture", "A\n\nB\n---\nC", false).unwrap(),
        )
        .unwrap();
        for query in ["Brzeg rzeki", "Personal fixture"] {
            let id = search(&db, query, 0).unwrap().songs[0].id.clone();
            let read = || stored_song(&db, id.parse().unwrap()).unwrap();
            let mut session = Session::default();
            let request = session.begin_preview();
            let preview = session
                .select_preview(
                    request,
                    PreviewTarget::Library {
                        song_id: id.clone(),
                        index: 0,
                    },
                    Some(read()),
                )
                .unwrap()
                .unwrap();
            let song = read();
            session.enqueue(&song.title, &song.verses).unwrap();
            let request = session.begin_library_play();
            assert!(
                session
                    .play_library(request, id.clone(), read(), 0)
                    .unwrap()
            );
            let page = session
                .slide_page(true, &preview.revision, 0)
                .unwrap()
                .unwrap();
            for (index, staged) in page.slides.iter().enumerate() {
                let queued = &session.deck()[3 + index];
                assert_eq!(queued.text, staged.text);
                assert_eq!(session.audience().slide.text, staged.text);
                assert!(
                    matches!(session.operator().live_origin, LiveOrigin::Library { index: at, .. } if at == index as u32)
                );
                session.apply(PresentationAction::Next).unwrap();
            }
            assert!(!session.apply(PresentationAction::Next).unwrap());
        }
        assert!(stored_song(&db, i64::MAX).is_err());
    }

    #[test]
    fn stored_play_is_detached_atomic_and_independent_of_capacity() {
        let mut session = Session::default();
        let song = || {
            fixture(&[
                "start\n\n---\ncontinued",
                "middle",
                "start\n\n---\ncontinued",
            ])
        };
        session.enqueue("Full", &vec!["part".into(); 4997]).unwrap();
        assert_eq!(session.bootstrap().remaining_capacity, 0);
        assert!(session.enqueue("Overflow", &song().verses).is_err());
        let request = session.begin_library_play();
        assert!(
            session
                .play_library(request, "1".into(), song(), 4)
                .is_err()
        );
        assert!(
            session
                .play_library(request, "1".into(), fixture(&["  "]), 0)
                .is_err()
        );
        assert!(
            session
                .play_library(request, "1".into(), fixture(&vec!["x"; 5001]), 0)
                .is_err()
        );
        assert_eq!(session.audience().revision, "0");
        assert!(
            session
                .play_library(request, "1".into(), song(), 0)
                .unwrap()
        );
        session.set_output(OutputStatus::Active);
        assert!(session.acknowledge("1"));
        assert!(
            !session
                .play_library(request, "1".into(), song(), 0)
                .unwrap()
        );
        assert!(session.operator().confirmed);
        let mut oversized = fixture(&["verse"; 512]);
        oversized.title = "x".repeat(1024 * 1024);
        let before = serde_json::to_value(session.operator()).unwrap();
        assert!(
            session
                .play_library(request, "1".into(), oversized, 0)
                .is_err()
        );
        assert_eq!(serde_json::to_value(session.operator()).unwrap(), before);
        let first = session.audience().slide;
        assert!(
            session
                .play_library(request, "1".into(), song(), 2)
                .unwrap()
        );
        assert_eq!(first.text, session.audience().slide.text);
        assert_ne!(first.id, session.audience().slide.id);
        assert!(!session.apply(PresentationAction::Next).unwrap());
        assert_eq!(session.audience().revision, "2");
        assert!(
            session
                .apply(PresentationAction::Publish { slide_id: 1 })
                .unwrap()
        );
        assert!(matches!(
            session.operator().live_origin,
            LiveOrigin::Queue { slide_id: 1, .. }
        ));
    }

    #[test]
    fn large_preview_pages_survive_live_navigation_but_not_preview_changes() {
        let mut session = Session::default();
        session.enqueue("Full", &vec!["part".into(); 4997]).unwrap();
        let title = "🎵".repeat(160);
        let body = "\u{1}".repeat(64);
        let song = StoredSong {
            title,
            ..fixture(&vec![body.as_str(); 2048])
        };
        let target = |index| PreviewTarget::Library {
            song_id: "1".into(),
            index,
        };
        let request = session.begin_preview();
        let preview = session
            .select_preview(request, target(0), Some(song))
            .unwrap()
            .unwrap();
        let page = session
            .slide_page(true, &preview.revision, 0)
            .unwrap()
            .unwrap();
        let mut next = page.next_offset;
        assert!(next.is_some());
        assert!(crate::wire::size(&page, crate::wire::LIMIT).is_some());
        session.apply(PresentationAction::Next).unwrap();
        while let Some(offset) = next {
            let page = session
                .slide_page(true, &preview.revision, offset)
                .unwrap()
                .unwrap();
            assert!(crate::wire::size(&page, crate::wire::LIMIT).is_some());
            assert!(page.slides.iter().all(|slide| slide.text == body));
            next = page.next_offset;
            if next.is_none() {
                assert_eq!(offset as usize + page.slides.len(), 2048);
            }
        }
        let request = session.begin_preview();
        session
            .select_preview(
                request,
                PreviewTarget::LibraryPart {
                    snapshot: preview.library.as_ref().unwrap().snapshot.clone(),
                    index: 1,
                },
                None,
            )
            .unwrap();
        assert!(
            session
                .slide_page(true, &preview.revision, 0)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn full_byte_queue_does_not_block_a_library_play_or_its_replacement() {
        let mut session = Session::default();
        session.fill_queue(0);
        assert_eq!(
            session.enqueue("Overflow", &["x".into()]),
            Err("Queue full")
        );
        let before = session.bootstrap();
        let body = "\u{1}".repeat(limits::TEXT_BYTES);
        for (id, body) in [("1", body.as_str()), ("2", "Replacement")] {
            let request = session.begin_library_play();
            assert!(
                session
                    .play_library(request, id.into(), fixture(&[body]), 0)
                    .unwrap()
            );
            assert_eq!(session.audience().slide.text, body);
            assert!(crate::wire::checked(session.audience()).is_ok());
        }
        let after = session.bootstrap();
        assert_eq!(after.queue_revision, before.queue_revision);
        assert_eq!(after.preview.revision, before.preview.revision);
    }

    #[test]
    fn stop_cancels_pending_library_play_and_blackout_does_not() {
        let mut session = Session::default();
        for was_playing in [true, false] {
            let request = session.begin_library_play();
            assert_eq!(session.apply(PresentationAction::Stop), Ok(was_playing));
            assert!(
                !session
                    .play_library(request, "1".into(), fixture(&["late"]), 0)
                    .unwrap()
            );
            assert_eq!(session.audience().revision, "1");
            assert!(!session.operator().playing);
        }
        let request = session.begin_library_play();
        session
            .apply(PresentationAction::SetBlackout { enabled: true })
            .unwrap();
        assert!(
            session
                .play_library(request, "1".into(), fixture(&["masked"]), 0)
                .unwrap()
        );
        assert_eq!(session.audience().revision, "3");
        assert!(session.audience().blackout && session.operator().playing);
        session
            .apply(PresentationAction::SetBlackout { enabled: false })
            .unwrap();
        assert_eq!(session.audience().slide.text, "masked");
    }

    #[test]
    fn a_newer_queue_intent_invalidates_a_pending_library_read_even_when_it_fails() {
        let mut session = Session::default();
        let request = session.begin_library_play();
        assert!(
            session
                .apply(PresentationAction::Publish { slide_id: u32::MAX })
                .is_err()
        );
        let before = serde_json::to_value(session.operator()).unwrap();
        assert!(
            !session
                .play_library(request, "1".into(), fixture(&["Late"]), 0)
                .unwrap()
        );
        assert_eq!(serde_json::to_value(session.operator()).unwrap(), before);
    }

    #[test]
    fn play_reads_fresh_same_song_content_after_a_revision_change() {
        let mut session = Session::default();
        let first = session.begin_library_play();
        assert!(
            session
                .play_library(first, "1".into(), fixture(&["Original"]), 0)
                .unwrap()
        );
        let second = session.begin_library_play();
        let replacement = StoredSong {
            revision: "2".into(),
            ..fixture(&["Replacement"])
        };
        assert!(
            session
                .play_library(second, "1".into(), replacement, 0)
                .unwrap()
        );
        assert_eq!(session.audience().slide.text, "Replacement");
    }

    #[test]
    fn preview_reads_are_ordered_and_identity_never_falls_back_to_queue() {
        let mut session = Session::default();
        let slow = session.begin_preview();
        let newest = session.begin_preview();
        session
            .select_preview(
                newest,
                PreviewTarget::Library {
                    song_id: "B".into(),
                    index: 0,
                },
                Some(fixture(&["library B", "second"])),
            )
            .unwrap();
        assert!(
            session
                .select_preview(
                    slow,
                    PreviewTarget::Library {
                        song_id: "A".into(),
                        index: 0
                    },
                    Some(fixture(&["library A"]))
                )
                .unwrap()
                .is_none()
        );
        assert_eq!(
            session.preview_frame().slide.id,
            session.audience().slide.id
        );
        assert_eq!(session.preview_frame().slide.text, "library B");
        session.edit(QueueEdit::Remove { entry: 1 }).unwrap();
        assert!(matches!(
            session.operator().live_origin,
            LiveOrigin::Removed
        ));
        assert_eq!(session.preview_frame().slide.text, "library B");
        let request = session.begin_preview();
        session
            .select_preview(request, PreviewTarget::Queue { slide_id: 2 }, None)
            .unwrap();
        session.edit(QueueEdit::Remove { entry: 2 }).unwrap();
        session.enqueue("New", &["new".into()]).unwrap();
        assert!(session.bootstrap().preview.target.is_none());
        assert!(session.preview_frame().blackout);
        assert_eq!(session.audience().revision, "0");
    }

    #[test]
    fn opening_an_imported_song_previews_every_verse_before_typing() {
        let mut db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        import_into(&mut db, import::parse(import::SAMPLE).unwrap()).unwrap();
        let matches = search(&db, "Brzeg rzeki", 0).unwrap();
        let song = stored_song(&db, matches.songs[0].id.parse().unwrap()).unwrap();
        assert_eq!(song.verses.len(), 2);
        let body = song.editor_text();
        assert_eq!(body, song.verses.join("\n\n"));
        let slides = crate::presentation::draft(&song.title, &body, false, false, 1).unwrap();
        assert_eq!(slides.len(), 1);
        assert_eq!(slides[0].text, body);
        let split = crate::presentation::draft(&song.title, &body, false, true, 1).unwrap();
        assert_eq!(split.len(), song.verses.len());
        for (slide, verse) in split.iter().zip(&song.verses) {
            assert_eq!(&slide.text, verse);
        }
    }

    #[test]
    fn finds_generated_titles_and_lyrics_without_polish_diacritics() {
        let mut db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        let lyrics = "Łąka o świcie\n\nŻółte źdźbła";
        let title = draft_title("", lyrics);
        import_into(&mut db, manual_song(title, lyrics, false).unwrap()).unwrap();
        for query in ["laka o swicie", "zolte zdzbla", "żółte źdźbła"] {
            assert_eq!(
                search(&db, query, 0).unwrap().songs[0].title,
                "Łąka o świcie"
            );
        }
    }

    #[test]
    fn saving_lyrics_preserves_spacing_inside_a_part() {
        let lyrics = "First line\n\n\nSecond line\n---\nNext part";
        let data = manual_song("Edited song", lyrics, false).unwrap();
        assert_eq!(
            data.songs[0].verses,
            ["First line\n\n\nSecond line", "Next part"]
        );
        let mut db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        import_into(&mut db, data).unwrap();
        let matches = search(&db, "Edited song", 0).unwrap();
        let song = stored_song(&db, matches.songs[0].id.parse().unwrap()).unwrap();
        assert_eq!(song.editor_text(), lyrics);
    }

    #[test]
    fn manual_lyrics_split_on_blank_lines_and_are_searchable() {
        let data = manual_song(
            "  Własna pieśń  ",
            "Jedna linia\r\nDruga linia\r\n \r\nNowa zwrotka",
            true,
        )
        .unwrap();
        assert_eq!(
            data.songs[0].verses,
            ["Jedna linia\nDruga linia", "Nowa zwrotka"]
        );
        let mut db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        assert_eq!(import_into(&mut db, data).unwrap().imported, 1);
        assert_eq!(
            search(&db, "zwrotka", 0).unwrap().songs[0].title,
            "Własna pieśń"
        );
        assert_eq!(
            import_into(
                &mut db,
                manual_song("Własna pieśń", "Other text", false).unwrap()
            )
            .unwrap()
            .duplicates,
            1
        );
        assert!(manual_song("No lyrics", " \n ", false).is_err());
    }

    #[test]
    fn indexes_polish_words_numbers_and_lyrics_and_ignores_duplicate_imports() {
        let mut db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        assert_eq!(
            import_into(&mut db, import::parse(import::SAMPLE).unwrap())
                .unwrap()
                .imported,
            10
        );
        assert_eq!(
            import_into(&mut db, import::parse(import::SAMPLE).unwrap())
                .unwrap()
                .duplicates,
            10
        );
        assert_eq!(
            search(&db, "lagodne", 0).unwrap().songs[0].title,
            "Łagodne wybrzeże"
        );
        assert_eq!(search(&db, "slady", 0).unwrap().songs[0].number, "102");
        assert_eq!(
            search(&db, "103", 0).unwrap().songs[0].title,
            "Cisza między słowami"
        );
        assert!(search(&db, "no such song", 0).unwrap().songs.is_empty());
        assert_eq!(search(&db, "", 0).unwrap().songs.len(), 10);
    }

    #[test]
    fn a_saved_songbook_is_available_from_a_new_connection() {
        let dir =
            std::env::temp_dir().join(format!("psalmopen-library-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("test.sqlite");
        let library = Library::new(file.clone());
        library
            .with_db(|db| import_into(db, import::parse(import::SAMPLE)?))
            .unwrap();
        drop(library);
        let reopened = Library::new(file.clone());
        let page = reopened
            .with_db(|db| search(db, "101", 0).map_err(|error| error.to_string()))
            .unwrap();
        assert_eq!(page.songs.len(), 1);
        drop(reopened);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
