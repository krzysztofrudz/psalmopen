mod import;

use crate::contracts::{ImportSummary, SongMatch, SongSearchPage};
use rusqlite::{Connection, params, params_from_iter, types::Value};
use std::{path::PathBuf, sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager, async_runtime};

const PAGE_SIZE: usize = 50;
const PERSONAL_BOOK: &str = "PsalmOpen · Własne pieśni";

fn manual_song(title: &str, lyrics: &str) -> Result<import::Import, String> {
    let title = title.trim();
    let lyrics = lyrics.replace("\r\n", "\n").replace('\r', "\n");
    if title.is_empty() || title.chars().count() > 160 || lyrics.len() > 128 * 1024 {
        return Err("Invalid title or lyrics length".into());
    }
    let mut verses = Vec::new();
    let mut verse = Vec::new();
    for line in lyrics.lines() {
        if line.trim().is_empty() {
            if !verse.is_empty() {
                verses.push(serde_json::json!({"Text": verse.join("\n")}));
                verse.clear();
            }
        } else {
            verse.push(line);
        }
    }
    if !verse.is_empty() {
        verses.push(serde_json::json!({"Text": verse.join("\n")}));
    }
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
pub async fn save_song(app: AppHandle, title: String, lyrics: String) -> Result<SongMatch, String> {
    run(app, move |db| {
        let data = manual_song(&crate::presentation::draft_title(&title, &lyrics), &lyrics)?;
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
    let (_, verses) = read_song(app, id).await?;
    Ok(verses.join("\n\n"))
}

pub async fn read_song(app: AppHandle, id: String) -> Result<(String, Vec<String>), String> {
    let id = id.parse::<i64>().map_err(|_| "Invalid song ID")?;
    run(app, move |db| {
        let (title, verses): (String, String) = db
            .query_row(
                "SELECT title, verses FROM songs WHERE id = ?",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|error| error.to_string())?;
        Ok((
            title,
            serde_json::from_str(&verses).map_err(|error| error.to_string())?,
        ))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_generated_titles_and_lyrics_without_polish_diacritics() {
        let mut db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        let lyrics = "Łąka o świcie\n\nŻółte źdźbła";
        let title = crate::presentation::draft_title("", lyrics);
        import_into(&mut db, manual_song(&title, lyrics).unwrap()).unwrap();
        for query in ["laka o swicie", "zolte zdzbla", "żółte źdźbła"] {
            assert_eq!(
                search(&db, query, 0).unwrap().songs[0].title,
                "Łąka o świcie"
            );
        }
    }

    #[test]
    fn manual_lyrics_split_on_blank_lines_and_are_searchable() {
        let data = manual_song(
            "  Własna pieśń  ",
            "Jedna linia\r\nDruga linia\r\n \r\nNowa zwrotka",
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
            import_into(&mut db, manual_song("Własna pieśń", "Other text").unwrap())
                .unwrap()
                .duplicates,
            1
        );
        assert!(manual_song("No lyrics", " \n ").is_err());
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
