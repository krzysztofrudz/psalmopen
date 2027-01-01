use super::{PERSONAL_BOOK, StoredSong, adapt, import};
use crate::{
    contracts::{ArrangementChoice, PlaybackIdentity, SongPreparation, SongReview},
    limits,
};
use psalmopen::{
    json_text,
    song::{ErrorKind, LocalRevision, OriginFormat, Song, arrangement_index},
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::value::RawValue;
use std::{borrow::Cow, time::Duration};

pub(super) const VERSION: u32 = 2;
const SONGS_V1: &str = "CREATE TABLE songs (
    id INTEGER PRIMARY KEY, book TEXT NOT NULL, source_key TEXT NOT NULL,
    title TEXT NOT NULL, number TEXT NOT NULL, author TEXT NOT NULL,
    composer TEXT NOT NULL, copyright TEXT NOT NULL, ccli TEXT NOT NULL,
    verses TEXT NOT NULL, UNIQUE (book, source_key)
)";
const FTS: &str = "CREATE VIRTUAL TABLE IF NOT EXISTS song_search USING fts5(
    title, number, author, lyrics, tokenize = 'unicode61 remove_diacritics 2'
)";
const SONG_DATA: &str = "CREATE TABLE song_data (
    id INTEGER PRIMARY KEY REFERENCES songs(id) ON DELETE CASCADE,
    state TEXT NOT NULL CHECK (state IN ('ready', 'legacy_review', 'order_review')),
    payload TEXT, revision INTEGER, choice TEXT, reason TEXT, field TEXT, source_fragment TEXT
)";

pub(super) enum SongData<'a> {
    Ready(String),
    LegacyReview { reason: &'a str, field: &'a str },
    OrderReview(&'a import::ReviewInput),
}

pub(super) fn source_match(
    db: &Connection,
    book: &str,
    song: &import::Song,
) -> rusqlite::Result<Option<(i64, bool, bool)>> {
    let exact = db
        .query_row(
            "SELECT s.id,d.state<>'ready' FROM songs s JOIN song_data d ON d.id=s.id
         WHERE s.book=? AND s.source_key=?",
            params![book, song.key],
            |row| Ok((row.get(0)?, row.get(1)?, false)),
        )
        .optional()?;
    if let Some(key) = &song.legacy_key {
        // Migrated playable rows have legacy origin; migrated review rows have no payload.
        // Newly imported v2 records with this spelling must not alias each other.
        let legacy = db
            .query_row(
                "SELECT s.id,d.state<>'ready' FROM songs s JOIN song_data d ON d.id=s.id
             WHERE s.book=? AND s.source_key=? AND CASE
               WHEN d.state='legacy_review' THEN 1
               WHEN d.state='ready' AND octet_length(d.payload)<=?3
                 THEN json_extract(d.payload,'$.origin.format')='legacy'
               ELSE 0 END",
                params![book, key, limits::FILE_BYTES as i64],
                |row| Ok((row.get(0)?, row.get(1)?, true)),
            )
            .optional()?;
        if legacy.is_some() {
            return Ok(legacy);
        }
    }
    Ok(exact)
}

impl SongData<'_> {
    pub(super) fn insert(&self, db: &Connection, id: i64) -> rusqlite::Result<()> {
        let (state, payload, reason, field, original) = match self {
            Self::Ready(payload) => ("ready", Some(payload.as_str()), None, None, None),
            Self::LegacyReview { reason, field } => {
                ("legacy_review", None, Some(*reason), Some(*field), None)
            }
            Self::OrderReview(review) => (
                "order_review",
                None,
                Some(review.reason),
                Some(review.field.as_str()),
                Some(review.original.as_str()),
            ),
        };
        let revision = payload.map(|_| LocalRevision::INITIAL.get() as i64);
        db.execute(
            "INSERT INTO song_data(id,state,payload,revision,reason,field,source_fragment) VALUES(?,?,?,?,?,?,?)",
            params![id,state,payload,revision,reason,field,original],
        )?;
        Ok(())
    }
}

#[cfg(test)]
pub(super) fn initialize_v1(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(&format!(
        "BEGIN;
         {SONGS_V1};
         {FTS};
         PRAGMA user_version = 1;
         COMMIT;"
    ))
}

pub(super) fn version(db: &Connection) -> rusqlite::Result<u32> {
    db.pragma_query_value(None, "user_version", |row| row.get(0))
}

pub(super) fn has_song_data(db: &Connection) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='song_data')",
        [],
        |row| row.get(0),
    )
}

pub(super) fn initialize(db: &Connection) -> rusqlite::Result<()> {
    db.busy_timeout(Duration::from_secs(3))?;
    db.pragma_update(None, "foreign_keys", true)?;
    if version(db)? == VERSION && has_song_data(db)? {
        return Ok(());
    }
    let tx = rusqlite::Transaction::new_unchecked(db, TransactionBehavior::Immediate)?;
    match version(&tx)? {
        VERSION => {
            if !has_song_data(&tx)? {
                // Early v2 builds kept this state inline. Preserve those databases too,
                // without rewriting their source rows or rebuilding an intact index.
                tx.execute_batch(SONG_DATA)?;
                tx.execute(
                    "INSERT INTO song_data(id,state,payload,revision,choice,reason,field,source_fragment)
                     SELECT id,state,payload,revision,choice,reason,field,source_fragment FROM songs",
                    [],
                )?;
            }
            return tx.commit();
        }
        0 => tx.execute_batch(&format!("{SONGS_V1}; {FTS};"))?,
        1 => {}
        _ => return Err(rusqlite::Error::InvalidQuery),
    }
    // A small UPDATE can make SQLite load and rewrite an entire legacy row.
    // Keep diagnostics and canonical payloads separately and leave v1 columns intact.
    tx.execute_batch(SONG_DATA)?;
    let mut next: Option<i64> = tx.query_row("SELECT min(id) FROM songs", [], |row| row.get(0))?;
    while let Some(id) = next {
        migrate_row(&tx, id)?;
        next = tx
            .query_row(
                "SELECT id FROM songs WHERE id > ? ORDER BY id LIMIT 1",
                [id],
                |row| row.get(0),
            )
            .optional()?;
    }
    rebuild_in(&tx)?;
    tx.pragma_update(None, "user_version", VERSION)?;
    tx.commit()
}

fn migrate_row(db: &Connection, id: i64) -> rusqlite::Result<()> {
    let mut stmt = db.prepare(
        "SELECT
            CASE WHEN octet_length(book) <= ?2 THEN book END,
            CASE WHEN octet_length(title) <= ?2 THEN title END,
            CASE WHEN octet_length(number) <= ?2 THEN number END,
            CASE WHEN octet_length(author) <= ?2 THEN author END,
            CASE WHEN octet_length(composer) <= ?2 THEN composer END,
            CASE WHEN octet_length(copyright) <= ?2 THEN copyright END,
            CASE WHEN octet_length(ccli) <= ?2 THEN ccli END,
            CASE WHEN octet_length(verses) <= ?3 THEN verses END
         FROM songs WHERE id = ?1",
    )?;
    let mut rows = stmt.query(params![
        id,
        limits::METADATA_BYTES as i64,
        crate::wire::LIMIT as i64
    ])?;
    let row = rows.next()?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    let text = |index| {
        row.get_ref(index)
            .ok()
            .and_then(|value| value.as_str().ok())
    };
    let title = text(1).unwrap_or_default();
    let parts = text(7)
        .map(decode_parts)
        .unwrap_or(Err("Invalid legacy lyrics"));
    if matches!(parts, Err("Not enough memory")) {
        return Err(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_NOMEM),
            None,
        ));
    }
    let issue = match (limits::title(title), &parts) {
        (Err(_), _) => Some(("invalidTitle", "$.title")),
        (_, Err(_)) => Some(("invalidLyrics", "$.sections")),
        _ => [
            (0, "$.origin.bookTitle"),
            (2, "$.origin.number"),
            (3, "$.credits"),
            (4, "$.credits"),
            (5, "$.copyright"),
            (6, "$.ccli"),
        ]
        .into_iter()
        .find(|&(index, _)| text(index).is_none())
        .map(|(_, path)| ("invalidMetadata", path)),
    };
    if let Some((reason, field)) = issue {
        return SongData::LegacyReview { reason, field }.insert(db, id);
    }
    let book = text(0).unwrap_or_default();
    let mut source = import::Song::flat(title, parts.unwrap_or_default());
    source.number = text(2).unwrap_or_default().into();
    source.author = text(3).unwrap_or_default().into();
    source.composer = text(4).unwrap_or_default().into();
    source.copyright = text(5).unwrap_or_default().into();
    source.ccli = text(6).unwrap_or_default().into();
    let format = if book == PERSONAL_BOOK {
        OriginFormat::Personal
    } else {
        OriginFormat::Legacy
    };
    match adapt::canonical(book, &source, format) {
        Ok(song) => {
            let payload =
                serde_json::to_string(song.payload()).map_err(|_| rusqlite::Error::InvalidQuery)?;
            SongData::Ready(payload).insert(db, id)
        }
        Err(error) if error.kind == ErrorKind::Allocation => Err(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_NOMEM),
            None,
        )),
        Err(error) => SongData::LegacyReview {
            reason: "invalidMetadata",
            field: &error.path,
        }
        .insert(db, id),
    }
}

pub(super) fn rebuild(db: &mut Connection) -> rusqlite::Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    rebuild_in(&tx)?;
    tx.commit()
}

fn rebuild_in(db: &Connection) -> rusqlite::Result<()> {
    db.execute("DELETE FROM song_search", [])?;
    let mut statement = db.prepare(
        "SELECT s.id,d.state,
             CASE WHEN d.state='ready' AND octet_length(d.payload)<=?1 THEN d.payload END,
             CASE WHEN d.state<>'ready' AND octet_length(s.verses)<=?3 THEN s.verses END,
             CASE WHEN octet_length(s.title)<=?2 THEN s.title END,
             CASE WHEN octet_length(s.number)<=?2 THEN s.number END,
             CASE WHEN octet_length(s.author)<=?2 THEN s.author END,
             CASE WHEN octet_length(s.composer)<=?2 THEN s.composer END
          FROM songs s JOIN song_data d ON d.id=s.id ORDER BY s.id",
    )?;
    let mut rows = statement.query(params![
        limits::FILE_BYTES as i64,
        limits::METADATA_BYTES as i64,
        crate::wire::LIMIT as i64
    ])?;
    while let Some(row) = rows.next()? {
        let text = |index| {
            row.get_ref(index)
                .ok()
                .and_then(|value| value.as_str().ok())
        };
        let id = row.get(0)?;
        let author = format!(
            "{} {}",
            text(6).unwrap_or_default(),
            text(7).unwrap_or_default()
        );
        let number = text(5).unwrap_or_default();
        if text(1) == Some("ready") {
            let payload = text(2).ok_or(rusqlite::Error::InvalidQuery)?;
            let song = Song::parse(payload).map_err(|_| rusqlite::Error::InvalidQuery)?;
            index(
                db,
                id,
                &song.payload().title,
                number,
                &author,
                &song.lyrics_for_index(),
            )?;
        } else {
            let title: String = text(4)
                .unwrap_or_default()
                .trim()
                .chars()
                .take(160)
                .collect();
            let parts = text(3)
                .map(decode_parts)
                .unwrap_or(Err("Invalid legacy lyrics"));
            if matches!(parts, Err("Not enough memory")) {
                return Err(rusqlite::Error::SqliteFailure(
                    rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_NOMEM),
                    None,
                ));
            }
            index(
                db,
                id,
                &title,
                number,
                &author,
                &parts.unwrap_or_default().join("\n"),
            )?;
        }
    }
    Ok(())
}

pub(super) fn index(
    db: &Connection,
    id: i64,
    title: &str,
    number: &str,
    author: &str,
    lyrics: &str,
) -> rusqlite::Result<()> {
    #[cfg(test)]
    INDEX_FAILURE.with(|counter| {
        if let Some(remaining) = counter.get() {
            if remaining == 0 {
                counter.set(None);
                return Err(rusqlite::Error::SqliteFailure(
                    rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_FULL),
                    None,
                ));
            }
            counter.set(Some(remaining - 1));
        }
        Ok(())
    })?;
    db.prepare("INSERT INTO song_search(rowid,title,number,author,lyrics) VALUES(?,?,?,?,?)")?
        .execute(params![
            id,
            no_stroke(title),
            number,
            no_stroke(author),
            no_stroke(lyrics)
        ])?;
    Ok(())
}

#[cfg(test)]
thread_local! {
    pub(super) static INDEX_FAILURE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

pub(super) fn no_stroke(value: &str) -> String {
    value.replace(['ł', 'Ł'], "l")
}

pub(super) fn recovery_fold(value: &str) -> String {
    value
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|ch| !matches!(ch, '\u{0300}'..='\u{036f}'))
        .map(|ch| match ch {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            _ => ch,
        })
        .collect()
}

pub(super) fn register_recovery_fold(db: &Connection) -> rusqlite::Result<()> {
    use rusqlite::functions::FunctionFlags;
    db.create_scalar_function(
        "psalmopen_recovery_fold",
        1,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_DIRECTONLY,
        |context| Ok(context.get_raw(0).as_str().ok().map(recovery_fold)),
    )
}
pub(super) fn decode_parts(raw: &str) -> Result<Vec<String>, &'static str> {
    let raw: &RawValue = serde_json::from_str(raw).map_err(|_| "Invalid legacy lyrics")?;
    let mut bytes = 0;
    let mut parts = Vec::new();
    import::visit_array(raw, |part| {
        limits::add(parts.len(), 1, limits::SLIDES, "Too many slides")?;
        let part =
            json_text::decode(part, limits::TEXT_BYTES - bytes, false).map_err(
                |error| match error {
                    json_text::Error::Invalid => "Invalid legacy lyrics",
                    json_text::Error::Limit => "Lyrics exceed 128 KiB",
                    json_text::Error::Allocation => "Not enough memory",
                },
            )?;
        if part.trim().is_empty() {
            return Err("Invalid legacy lyrics");
        }
        bytes += part.len();
        parts.try_reserve(1).map_err(|_| "Not enough memory")?;
        parts.push(match part {
            Cow::Borrowed(value) => limits::copy(value)?,
            Cow::Owned(value) => value,
        });
        Ok(())
    })
    .map_err(|error| match error {
        import::ArrayError::Invalid => "Invalid legacy lyrics",
        import::ArrayError::Item(reason) => reason,
    })?;
    if parts.is_empty() {
        return Err("Invalid legacy lyrics");
    }
    Ok(parts)
}

pub(super) fn song(db: &Connection, id: i64) -> Result<StoredSong, String> {
    // Review rows must not carry a playable payload, even when a caller knows the row ID.
    let (payload, choice, revision) = db.query_row(
        "SELECT payload,choice,revision FROM song_data WHERE id=? AND state='ready' AND octet_length(payload)<=?",
        params![id, limits::FILE_BYTES as i64],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?, row.get::<_, i64>(2)?)),
    ).map_err(|_| "Song cannot be played")?;
    let song = Song::parse(&payload).map_err(|error| error.to_string())?;
    let resolved = song.resolve(choice.as_deref()).map_err(|error| {
        if error.kind == ErrorKind::Selection {
            "arrangement-required".into()
        } else {
            error.to_string()
        }
    })?;
    Ok(StoredSong {
        title: resolved.title.into(),
        verses: resolved
            .occurrences
            .iter()
            .map(|slide| match song.payload().origin.format {
                OriginFormat::VideoPsalm | OriginFormat::Legacy => super::inline::plain(slide.text),
                _ => slide.text.to_owned(),
            })
            .collect(),
        personal: song.payload().origin.format == OriginFormat::Personal,
        revision: revision.to_string(),
        arrangement: resolved.arrangement.map(str::to_owned),
        occurrences: resolved
            .occurrences
            .iter()
            .map(|slide| crate::contracts::Occurrence {
                order_position: slide.order_position as u32,
                slide_index: slide.slide_index as u32,
            })
            .collect(),
    })
}

struct Choices {
    revision: String,
    saved: Option<String>,
    default: Option<String>,
    options: Vec<ArrangementChoice>,
}

fn choices(db: &Connection, id: i64) -> rusqlite::Result<Choices> {
    // Read only arrangement labels and identifiers; no lyric bodies cross this boundary.
    let (revision, saved, default) = db.query_row(
        "SELECT revision, choice, json_extract(payload,'$.defaultArrangement')
         FROM song_data WHERE id=? AND state='ready' AND octet_length(payload)<=?",
        params![id, limits::FILE_BYTES as i64],
        |row| Ok((row.get::<_, i64>(0)?.to_string(), row.get(1)?, row.get(2)?)),
    )?;
    let mut statement = db.prepare(
        "SELECT json_extract(a.value,'$.id'), json_extract(a.value,'$.name')
         FROM song_data d, json_each(d.payload,'$.arrangements') a
         WHERE d.id=? ORDER BY a.key LIMIT 64",
    )?;
    let options = statement
        .query_map([id], |row| {
            Ok(ArrangementChoice {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Choices {
        revision,
        saved,
        default,
        options,
    })
}

pub(super) fn playback_options(
    db: &Connection,
    id: i64,
) -> rusqlite::Result<(Option<PlaybackIdentity>, Option<SongPreparation>)> {
    let choices = choices(db, id)?;
    let selected = arrangement_index(
        choices.options.iter().map(|choice| choice.id.as_str()),
        choices.saved.as_deref(),
        choices.default.as_deref(),
    );
    if let Some(selected) = selected {
        Ok((
            Some(PlaybackIdentity {
                song_id: id.to_string(),
                revision: choices.revision,
                arrangement: choices
                    .options
                    .get(selected)
                    .map(|choice| choice.id.clone()),
            }),
            None,
        ))
    } else {
        Ok((
            None,
            Some(SongPreparation {
                revision: choices.revision,
                choices: choices.options,
            }),
        ))
    }
}

pub(super) fn prepare(
    db: &mut Connection,
    id: i64,
    revision: &str,
    choice: &str,
) -> Result<(), String> {
    if revision.len() > 20 || choice.len() > 64 {
        return Err("Stale arrangement choice".into());
    }
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|error| error.to_string())?;
    let choices = choices(&tx, id).map_err(|_| "Cannot read stored song")?;
    if choices.revision != revision
        || choices.options.len() <= 1
        || !choices.options.iter().any(|option| option.id == choice)
    {
        return Err("Stale arrangement choice".into());
    }
    tx.execute(
        "UPDATE song_data SET choice=? WHERE id=?",
        params![choice, id],
    )
    .map_err(|error| error.to_string())?;
    tx.commit().map_err(|error| error.to_string())
}

pub(super) fn inspection(
    db: &Connection,
    id: i64,
    recovery: bool,
) -> Result<(Vec<String>, SongReview), String> {
    let (status, from) = if recovery {
        ("'legacy_review','recoveryReadOnly',''", "songs s")
    } else {
        (
            "d.state,d.reason,d.field",
            "songs s JOIN song_data d ON d.id=s.id",
        )
    };
    let sql = format!(
        "SELECT CASE WHEN octet_length(s.verses)<=?2 THEN s.verses END,{status} FROM {from} WHERE s.id=?1"
    );
    db.query_row(&sql, params![id, crate::wire::LIMIT as i64], |row| {
        let state: String = row.get(1)?;
        if state == "ready" {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let mut parts = row
            .get_ref(0)?
            .as_str()
            .ok()
            .and_then(|raw| decode_parts(raw).ok())
            .unwrap_or_default();
        if state == "order_review" {
            for part in &mut parts {
                *part = super::inline::plain(part);
            }
        }
        Ok((
            parts,
            SongReview {
                state,
                reason: row.get(2)?,
                field: row.get(3)?,
            },
        ))
    })
    .map_err(|_| "Cannot inspect song".into())
}

pub(super) fn copy_review(
    db: &mut Connection,
    id: i64,
    title: &str,
    order: &[u32],
) -> Result<i64, String> {
    let title = limits::title(title)?;
    if order.is_empty() || order.len() > limits::ORDER_REFS {
        return Err("invalid-copy-order".into());
    }
    let (parts, _) = inspection(db, id, false)?;
    let mut text = 0;
    let mut verses = Vec::new();
    verses
        .try_reserve_exact(order.len())
        .map_err(|_| "Not enough memory")?;
    for &index in order {
        let part = index
            .checked_sub(1)
            .and_then(|zero| parts.get(zero as usize))
            .ok_or("invalid-copy-order")?;
        text = limits::add(text, part.len(), limits::TEXT_BYTES, "invalid-copy-order")?;
        verses.push(part);
    }
    let row = import::Song::flat(
        title,
        verses
            .into_iter()
            .map(|part| limits::copy(part))
            .collect::<Result<_, _>>()?,
    );
    super::save_personal(db, row)
}
