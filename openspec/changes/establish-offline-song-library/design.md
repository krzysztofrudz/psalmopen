# Design

## Context

The presentation engine already owns live state in Rust. VideoPsalm songbooks are separate from agendas; some plain-text exports use bare property names and literal line breaks in strings. Public OpenLP importer code documents the known songbook fields, but a real deployment export is still needed to verify format variants.

## Goals / Non-Goals

**Goals:** Keep the entire search-to-publish workflow offline, make it testable with original fixtures, tolerate the documented plain-text format, and keep imports away from live output.

**Non-goals:** A generic VideoPsalm clone, archive handling, external catalog downloads, or new WebView filesystem capabilities.

## Decisions

- A browser file input reads only the file selected by the operator. Rust validates and parses at most 8 MiB. Accept strict JSON and a narrow compatibility pass for bare keys and literal line breaks. Store valid songs together in a transaction; report skipped and duplicate records and order fallbacks. Reimport does not overwrite existing songs.
- Use a local `rusqlite` connection and bundled SQLite/FTS5 so the search does not require platform SQLite installations or network access. Keep the database in the application data directory. Cap each search page and return metadata only.
- Validate the result ID in Rust, then append copies of the song parts to the current in-memory deck. Send an operator-only change signal. The operator reads the updated deck; the existing explicit Publish action remains the only way to publish the newly selected preview. Code continues to support live navigation and blackout.

## Risks / Trade-offs

- Export variants may have unknown order metadata; retain stored part order and show a warning if an explicit sequence is unreadable. Verify additional variants with a user-provided export before expanding support.
- Search normalization and rendering must work with Polish text; use original test data with diacritics, repeated choruses, quotes, and malformed records.
- SQLite persistence is separate from the queue: the library survives restart; the current rehearsal queue does not.
