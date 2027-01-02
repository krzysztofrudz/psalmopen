# Proposal

## Why

An operator who prepares a song in PsalmOpen needs to share it with another community without replacing the recipient's library. VideoPsalm import, recovery originals and SQLite backups leave this exchange unsupported.

## What Changes

- Publish versioned UTF-8 JSON documents for one song and a named songbook, with local Draft 2020-12 schemas, synthetic examples and authoring guidance.
- Export a song, a selection or a whole songbook from the regular library. Preserve unused sections, repeated references, arrangements, attribution and supported metadata.
- Import either document offline through the existing library workflow. Preview additions, duplicates and conflicts before committing. Keep existing songs and personal copies safe.
- Verify exchange between independent libraries, including repeat imports and re-export. Preserve VideoPsalm compatibility and existing recovery actions.

## Capabilities

### New Capabilities

- `native-songbook-format`: public document contracts, library exchange, validation, conflict handling and round-trip guarantees.

### Modified Capabilities

None. The existing canonical song and desktop runtime requirements continue to apply.

## Impact

The change affects Rust document validation, SQLite identity mapping and import staging, Tauri file dialogs, generated IPC types, library services and the bilingual Svelte library view. It adds public schemas and documentation for third-party authors. Database restore, synchronization, media, presentation queues and writing VideoPsalm files remain outside scope.
