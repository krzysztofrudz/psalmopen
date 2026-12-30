mod import;

use crate::contracts::{ImportSummary, SongMatch, SongSearchPage};
use crate::presentation::{SECTION_BREAK, draft_title, text_sections};
use rusqlite::{Connection, params, params_from_iter, types::Value};
use std::{path::PathBuf, sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager, async_runtime};

const PAGE_SIZE: usize = 50;
const PERSONAL_BOOK: &str = "PsalmOpen · Własne pieśni";

fn manual_song(
    title: &str,
    lyrics: &str,
    split_on_blank_lines: bool,
) -> Result<import::Import, String> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 160 || lyrics.len() > 128 * 1024 {
        return Err("Invalid title or lyrics length".into());
    }
    let verses: Vec<_> = text_sections(lyrics, split_on_blank_lines)
        .into_iter()
        .map(|verse| serde_json::json!({"Text": verse}))
        .collect();
    import::parse(
        &serde_json::json!({
            "Text": PERSONAL_BOOK,
            "Songs": [{"Text": title, "Verses": verses}]
        })
        .to_string(),
    )
}

pub struct Library {
    path: PathBuf,
    connection: Mutex<Option<Connection>>,
}

impl Library {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            connection: Mutex::new(None),
        }
    }

    fn with_db<T>(
        &self,
        action: impl FnOnce(&mut Connection) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut connection = self.connection.lock().map_err(|error| error.to_string())?;
        if connection.is_none() {
            std::fs::create_dir_all(self.path.parent().ok_or("Missing library directory")?)
                .map_err(|error| error.to_string())?;
            let db = Connection::open(&self.path).map_err(|error| error.to_string())?;
            initialize(&db).map_err(|error| error.to_string())?;
            *connection = Some(db);
        }
        let db = connection.as_mut().ok_or("Song library is unavailable")?;
        action(db)
    }
}

fn initialize(db: &Connection) -> rusqlite::Result<()> {
    db.busy_timeout(Duration::from_secs(3))?;
    let version = db.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))?;
    match version {
        0 => db.execute_batch(
            "BEGIN;
             CREATE TABLE IF NOT EXISTS songs (
                id INTEGER PRIMARY KEY, book TEXT NOT NULL, source_key TEXT NOT NULL,
                title TEXT NOT NULL, number TEXT NOT NULL, author TEXT NOT NULL,
                composer TEXT NOT NULL, copyright TEXT NOT NULL, ccli TEXT NOT NULL,
                verses TEXT NOT NULL, UNIQUE (book, source_key)
             );
             CREATE VIRTUAL TABLE IF NOT EXISTS song_search USING fts5(
                title, number, author, lyrics, tokenize = 'unicode61 remove_diacritics 2'
             );
             PRAGMA user_version = 1;
             COMMIT;",
        ),
        1 => Ok(()),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

fn no_stroke(value: &str) -> String {
    value.replace(['ł', 'Ł'], "l")
}

fn import_into(db: &mut Connection, data: import::Import) -> Result<ImportSummary, String> {
    let mut summary = ImportSummary {
        invalid: data.invalid,
        order_fallbacks: data.order_fallbacks,
        ..Default::default()
    };
    let transaction = db.transaction().map_err(|error| error.to_string())?;
    {
        let mut insert = transaction.prepare(
            "INSERT INTO songs (book, source_key, title, number, author, composer, copyright, ccli, verses)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT (book, source_key) DO NOTHING",
        ).map_err(|error| error.to_string())?;
        let mut index = transaction.prepare(
            "INSERT INTO song_search (rowid, title, number, author, lyrics) VALUES (?, ?, ?, ?, ?)",
        ).map_err(|error| error.to_string())?;
        for song in data.songs {
            let verses = serde_json::to_string(&song.verses).map_err(|error| error.to_string())?;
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
                    verses
                ])
                .map_err(|error| error.to_string())?;
            if added == 0 {
                summary.duplicates += 1;
                continue;
            }
            index
                .execute(params![
                    transaction.last_insert_rowid(),
                    no_stroke(&song.title),
                    song.number,
                    no_stroke(&format!("{} {}", song.author, song.composer)),
                    no_stroke(&song.verses.join("\n"))
                ])
                .map_err(|error| error.to_string())?;
            summary.imported += 1;
        }
    }
    transaction.commit().map_err(|error| error.to_string())?;
    Ok(summary)
}

fn search(db: &Connection, query: &str, offset: u32) -> rusqlite::Result<SongSearchPage> {
    let text = no_stroke(&query.chars().take(128).collect::<String>());
    let filter = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|term| !term.is_empty())
        .take(8)
        .map(|term| format!("\"{term}\"*"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut args = Vec::new();
    let sql = if filter.is_empty() {
        "SELECT id, title, book, number, author FROM songs ORDER BY title COLLATE NOCASE, id LIMIT ? OFFSET ?"
    } else {
        args.push(Value::Text(filter));
        "SELECT s.id, s.title, s.book, s.number, s.author FROM song_search
          JOIN songs s ON s.id = song_search.rowid WHERE song_search MATCH ?
          ORDER BY rank, s.id LIMIT ? OFFSET ?"
    };
    args.extend([
        Value::Integer(PAGE_SIZE as i64 + 1),
        Value::Integer(i64::from(offset)),
    ]);
    let mut statement = db.prepare(sql)?;
    let mut songs = statement
        .query_map(params_from_iter(args), |row| {
            Ok(SongMatch {
                id: row.get::<_, i64>(0)?.to_string(),
                title: row.get(1)?,
                book: row.get(2)?,
                number: row.get(3)?,
                author: row.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let has_more = songs.len() > PAGE_SIZE;
    songs.truncate(PAGE_SIZE);
    Ok(SongSearchPage { songs, has_more })
}

async fn run<T: Send + 'static>(
    app: AppHandle,
    action: impl FnOnce(&mut Connection) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    async_runtime::spawn_blocking(move || app.state::<Library>().with_db(action))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn save_song(
    app: AppHandle,
    title: String,
    lyrics: String,
    split_on_blank_lines: bool,
) -> Result<SongMatch, String> {
    run(app, move |db| {
        let data = manual_song(&draft_title(&title, &lyrics), &lyrics, split_on_blank_lines)?;
        let key = data.songs[0].key.clone();
        if import_into(db, data)?.imported == 0 {
            return Err("duplicate-song".into());
        }
        db.query_row(
            "SELECT id, title, book FROM songs WHERE book = ? AND source_key = ?",
            params![PERSONAL_BOOK, key],
            |row| {
                Ok(SongMatch {
                    id: row.get::<_, i64>(0)?.to_string(),
                    title: row.get(1)?,
                    book: row.get(2)?,
                    number: String::new(),
                    author: String::new(),
                })
            },
        )
        .map_err(|error| error.to_string())
    })
    .await
}

#[tauri::command]
pub async fn import_songbook(
    app: AppHandle,
    source: Option<String>,
) -> Result<ImportSummary, String> {
    run(app, move |db| {
        import_into(
            db,
            import::parse(source.as_deref().unwrap_or(import::SAMPLE))?,
        )
    })
    .await
}

#[tauri::command]
pub async fn search_songs(
    app: AppHandle,
    query: String,
    offset: u32,
) -> Result<SongSearchPage, String> {
    run(app, move |db| {
        search(db, &query, offset).map_err(|error| error.to_string())
    })
    .await
}

#[tauri::command]
pub async fn song_text(app: AppHandle, id: String) -> Result<String, String> {
    Ok(read_song(app, id).await?.editor_text())
}

pub struct StoredSong {
    pub title: String,
    pub verses: Vec<String>,
    personal: bool,
}

impl StoredSong {
    fn editor_text(&self) -> String {
        // Only personal copies have slide breaks chosen in the editor.
        let separator = if self.personal { SECTION_BREAK } else { "\n\n" };
        self.verses.join(separator)
    }
}

fn stored_song(db: &Connection, id: i64) -> Result<StoredSong, String> {
    let (title, verses, book): (String, String, String) = db
        .query_row(
            "SELECT title, verses, book FROM songs WHERE id = ?",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(|error| error.to_string())?;
    Ok(StoredSong {
        title,
        verses: serde_json::from_str(&verses).map_err(|error| error.to_string())?,
        personal: book == PERSONAL_BOOK,
    })
}

pub async fn read_song(app: AppHandle, id: String) -> Result<StoredSong, String> {
    let id = id.parse::<i64>().map_err(|_| "Invalid song ID")?;
    run(app, move |db| stored_song(db, id)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        contracts::{LiveOrigin, OutputStatus, PresentationAction, PreviewTarget, QueueEdit},
        presentation::Session,
    };

    fn fixture(parts: &[&str]) -> StoredSong {
        StoredSong {
            title: "Test song".into(),
            verses: parts.iter().map(|text| (*text).into()).collect(),
            personal: false,
        }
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
            for (index, (queued, staged)) in session.bootstrap().deck[3..]
                .iter()
                .zip(&preview.slides)
                .enumerate()
            {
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
        import_into(&mut db, manual_song(&title, lyrics, false).unwrap()).unwrap();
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
