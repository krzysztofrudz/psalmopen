use super::OpenLibrary;
use rusqlite::{
    Connection,
    backup::{Backup, StepResult},
};
use std::{
    fs::{self, File},
    io::{self, BufWriter, Read, Write},
    path::Path,
};

fn readable(state: &OpenLibrary) -> Result<(&Connection, bool), String> {
    match state {
        OpenLibrary::Ready(db) => Ok((db, false)),
        OpenLibrary::Recovery { db: Some(db), .. } => Ok((db, true)),
        OpenLibrary::Recovery { .. } => Err("Cannot read library".into()),
    }
}

pub(super) fn write(state: &OpenLibrary, id: Option<i64>, path: &Path) -> Result<(), String> {
    let (db, recovery) = readable(state)?;
    match id {
        Some(id) => stage(
            path,
            false,
            |file| finish_original(db, id, recovery, BufWriter::new(file)),
            publish,
        ),
        None => backup(db, path),
    }
}

fn finish_original(
    db: &Connection,
    id: i64,
    recovery: bool,
    mut output: impl Write,
) -> Result<(), String> {
    original(db, id, recovery, &mut output)?;
    output.flush().map_err(|e| e.to_string())
}

#[path = "staging.rs"]
mod staging;
use staging::publish;

fn check_sidecars(path: &Path) -> Result<(), String> {
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        match fs::symlink_metadata(name) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.to_string()),
            Ok(_) => return Err("SQLite sidecar exists; choose a fresh backup name".into()),
        }
    }
    Ok(())
}

// The writer borrows the same file that publication consumes. No staging name
// is reopened for SQLite, linked by path, or removed during cleanup.
fn stage(
    path: &Path,
    sqlite: bool,
    work: impl FnOnce(&mut File) -> Result<(), String>,
    commit: impl FnOnce(&mut staging::Staged, &Path) -> io::Result<()>,
) -> Result<(), String> {
    if sqlite {
        check_sidecars(path)?;
    }
    let mut staged = staging::create(path).map_err(|e| e.to_string())?;
    work(&mut staged.file)?;
    if sqlite {
        check_sidecars(path)?;
    }
    commit(&mut staged, path).map_err(|e| e.to_string())
}

pub(super) fn backup(db: &Connection, path: &Path) -> Result<(), String> {
    stage(
        path,
        true,
        |file| {
            copy_database(db, file, |backup| {
                backup.step(64).map_err(|e| e.to_string())
            })
        },
        publish,
    )
}

fn copy_database(
    db: &Connection,
    file: &mut File,
    mut step: impl FnMut(&Backup<'_, '_>) -> Result<StepResult, String>,
) -> Result<(), String> {
    let mut destination =
        Connection::open_with_flags_and_vfs("backup", rusqlite::OpenFlags::default(), "memdb")
            .map_err(|e| e.to_string())?;
    {
        let backup = Backup::new(db, &mut destination).map_err(|e| e.to_string())?;
        loop {
            match step(&backup)? {
                StepResult::Done => break,
                StepResult::More => (),
                _ => return Err("Database is busy; retry the backup".into()),
            }
        }
    }
    // SQLite's private memdb VFS exposes the finished image without a second
    // database-sized allocation. The borrow ends before close and publication.
    {
        let image = destination
            .serialize(rusqlite::MAIN_DB)
            .map_err(|e| e.to_string())?;
        file.write_all(&image).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
    }
    destination.close().map_err(|(_, e)| e.to_string())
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

#[cfg(test)]
mod tests {
    use super::super::tests_v2::Fixture;
    use super::*;

    fn source() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE song_data(id INTEGER PRIMARY KEY,state,source_fragment); INSERT INTO song_data VALUES(1,'order_review',zeroblob(600000));").unwrap();
        db
    }

    #[test]
    fn competing_destination_and_sidecars_survive_mid_backup() {
        for conflict in ["collision", "failure", "-wal", "-shm", "-journal"] {
            let fixture = Fixture::new();
            let path = fixture.db();
            let sidecar = conflict.starts_with('-');
            let target = if sidecar {
                path.with_file_name(format!("library.sqlite{conflict}"))
            } else {
                path.clone()
            };
            let db = source();
            let result = stage(
                &path,
                true,
                |work| {
                    let mut first = true;
                    copy_database(&db, work, |backup| {
                        let step = backup.step(64).unwrap();
                        if first {
                            assert!(matches!(step, StepResult::More));
                            first = false;
                            fs::write(&target, "initial").unwrap();
                            fs::remove_file(&target).unwrap();
                            fs::write(&target, "replacement").unwrap();
                            fs::hard_link(&target, path.with_file_name("identity")).unwrap();
                            if conflict == "failure" {
                                return Err("injected".into());
                            }
                        }
                        Ok(step)
                    })
                },
                publish,
            );
            assert!(result.is_err());
            assert_eq!(fs::read(&target).unwrap(), b"replacement");
            let identity = path.with_file_name("identity");
            fs::write(&identity, "same file").unwrap();
            assert_eq!(fs::read(&target).unwrap(), b"same file");
            assert_eq!(path.exists(), !sidecar);
            assert!(backup(&db, &path).is_err());
            assert_eq!(fs::read(&target).unwrap(), b"same file");
            assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 2);
        }
    }

    #[test]
    fn cleanup_preserves_replacements_after_publication() {
        let fixture = Fixture::new();
        let path = fixture.db();
        stage(
            &path,
            false,
            |file| file.write_all(b"owned").map_err(|e| e.to_string()),
            |work, dest| {
                publish(work, dest)?;
                #[cfg(unix)]
                {
                    fs::remove_file(dest)?;
                    fs::write(dest, "new destination")?;
                }
                Ok(())
            },
        )
        .unwrap();
        #[cfg(unix)]
        assert_eq!(fs::read(path).unwrap(), b"new destination");
        #[cfg(windows)]
        assert_eq!(fs::read(path).unwrap(), b"owned");
    }

    #[test]
    fn no_replacement_can_redirect_sqlite_publication_or_cleanup() {
        for fail in [false, true] {
            let fixture = Fixture::new();
            let path = fixture.db();
            let decoy = path.with_file_name("data");
            let result = stage(
                &path,
                true,
                |file| {
                    // No named work file exists on Unix. On Windows the exclusive
                    // open denies renaming or substituting the working entry.
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        assert_eq!(file.metadata().unwrap().nlink(), 0);
                    }
                    #[cfg(windows)]
                    {
                        let entry = fs::read_dir(path.parent().unwrap())
                            .unwrap()
                            .next()
                            .unwrap()
                            .unwrap()
                            .path();
                        assert!(fs::rename(&entry, &decoy).is_err());
                        assert!(File::create(&entry).is_err());
                    }
                    fs::write(&decoy, "before backup").unwrap();
                    copy_database(&source(), file, |backup| {
                        backup.step(64).map_err(|e| e.to_string())
                    })?;
                    assert_eq!(fs::read(&decoy).unwrap(), b"before backup");
                    Ok(())
                },
                |work, dest| {
                    fs::remove_file(&decoy)?;
                    fs::write(&decoy, "before publication")?;
                    if fail {
                        return Err(io::Error::other("injected"));
                    }
                    publish(work, dest)?;
                    fs::remove_file(&decoy)?;
                    fs::write(&decoy, "before cleanup")
                },
            );
            assert_eq!(result.is_err(), fail);
            assert_eq!(
                fs::read_to_string(decoy).unwrap(),
                if fail {
                    "before publication"
                } else {
                    "before cleanup"
                }
            );
            assert_eq!(path.exists(), !fail);
            if !fail {
                let copy =
                    Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                        .unwrap();
                assert_eq!(
                    copy.query_row("SELECT length(source_fragment) FROM song_data", [], |row| {
                        row.get::<_, i64>(0)
                    })
                    .unwrap(),
                    600000
                );
            }
        }
    }

    #[test]
    fn backup_includes_committed_wal_pages_without_reopening_a_work_path() {
        let fixture = Fixture::new();
        let db = Connection::open(fixture.db()).unwrap();
        db.execute_batch(
            "PRAGMA journal_mode=WAL; CREATE TABLE test(value); INSERT INTO test VALUES(42);",
        )
        .unwrap();
        let path = fixture.db().with_file_name("backup.sqlite");
        backup(&db, &path).unwrap();
        // Opening a WAL-mode database can itself create new sidecars.
        check_sidecars(&path).unwrap();
        let copy =
            Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(
            copy.query_row("SELECT value FROM test", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            42
        );
        assert_eq!(
            copy.query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
    }

    #[test]
    fn sidecar_inspection_fails_closed() {
        let fixture = Fixture::new();
        let path = fixture.db();
        fs::write(&path, "file").unwrap();
        assert!(check_sidecars(&path.join("nested")).is_err());
        #[cfg(unix)]
        {
            let dangling = path.with_file_name("fresh-wal");
            std::os::unix::fs::symlink("missing", &dangling).unwrap();
            let fresh = path.with_file_name("fresh");
            assert!(backup(&source(), &fresh).is_err());
            assert!(dangling.is_symlink() && !fresh.exists());
        }
    }

    #[test]
    fn busy_and_unsupported_publication_allow_explicit_retry() {
        let fixture = Fixture::new();
        let path = fixture.db();
        let db = source();
        let result = stage(
            &path,
            true,
            |work| copy_database(&db, work, |_| Ok(StepResult::Busy)),
            publish,
        );
        assert!(result.unwrap_err().contains("busy"));
        assert!(
            stage(
                &path,
                false,
                |_| Ok(()),
                |_, _| Err(io::ErrorKind::Unsupported.into())
            )
            .is_err()
        );
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 0);
        backup(&db, &path).unwrap();
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
        assert!(stage(&path, false, |_| Ok(()), publish).is_err());
        assert_eq!(db.total_changes(), 1);
    }

    #[test]
    fn original_write_and_flush_must_finish_before_publication() {
        struct Broken(bool);
        impl Write for Broken {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                if self.0 {
                    Ok(bytes.len())
                } else {
                    Err(io::Error::other("write"))
                }
            }
            fn flush(&mut self) -> io::Result<()> {
                Err(io::Error::other("flush"))
            }
        }
        let fixture = Fixture::new();
        let path = fixture.db();
        let db = source();
        for flush in [true, false] {
            let result = stage(
                &path,
                false,
                |_| finish_original(&db, 1, false, Broken(flush)),
                publish,
            );
            assert_eq!(result.unwrap_err(), if flush { "flush" } else { "write" });
            assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 0);
        }
        write(&OpenLibrary::Ready(db), Some(1), &path).unwrap();
        assert_eq!(fs::read(path).unwrap(), vec![0; 600000]);
    }
}
