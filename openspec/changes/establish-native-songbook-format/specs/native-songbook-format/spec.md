# Native songbook format

## Purpose

Let communities exchange songs and songbooks between independent PsalmOpen libraries offline while preserving authored content and protecting local edits.

## ADDED Requirements

### Requirement: Publish independent versioned documents
PsalmOpen SHALL publish local JSON Schema Draft 2020-12 files `song.schema.json` and `songbook.schema.json`, valid and invalid examples, and field, version and semantic validation rules. UTF-8 JSON v1 documents SHALL declare `format` and integer `formatVersion` 1. A `psalmopen.song` carries a portable `songId` and `song` payload. A `psalmopen.songbook` carries a nonblank `name` and a nonempty `songs` array of song documents with distinct IDs.

#### Scenario: An external author validates a book offline
- **WHEN** an author validates a standalone song and a book containing that document using only published local schemas
- **THEN** both pass structural validation without network access
- **AND** an empty book or a song missing its ID fails structural validation

### Requirement: Validate native input before staging
The library SHALL recognize documents by content, enforce the published structure and canonical semantic rules offline, and reject the entire invalid document with an actionable diagnostic. Native input SHALL use strict JSON and the 8 MiB file limit. Legacy VideoPsalm syntax repairs SHALL remain confined to VideoPsalm.

#### Scenario: Invalid native file resembles another format
- **WHEN** a native document has an unsupported version, unknown field, duplicate decoded member, invalid integer spelling or mixed VideoPsalm and native roots
- **THEN** import reports the error without trying a permissive parser or modifying the library

#### Scenario: The final entry fails semantic validation
- **WHEN** the final song repeats a portable ID, references a missing section or exceeds a canonical expansion budget
- **THEN** the diagnostic identifies the entry and cause, and no song is staged or saved

#### Scenario: Existing imports still work
- **WHEN** the operator selects a supported strict or legacy VideoPsalm songbook through the same import action
- **THEN** existing ordering, review, duplicate and warning behavior remains available

### Requirement: Export a precise library selection
The regular library SHALL offer standalone song export, export of a selection as a named book and export of an entire named book. Export SHALL preserve the requested scope and exclude database keys, private source fragments, machine paths, local revisions and session state. Every successful export SHALL pass the same native import checks.

#### Scenario: Selection and full book differ
- **GIVEN** a book with three songs and a search showing two
- **WHEN** the operator exports one personal song, the two selected results or the whole book
- **THEN** the corresponding file contains one song document, a book with exactly the two selections or a book with all three members respectively

#### Scenario: A selection cannot be shared intact
- **WHEN** the selection is empty, contains a review-only row or would exceed an import limit
- **THEN** the library explains the blocker and publishes no file
- **AND** the operator can revise the selection and retry

#### Scenario: Save is cancelled or interrupted
- **WHEN** the operator cancels, writing fails or another file occupies the destination before publication
- **THEN** no partial result is published and existing files remain untouched

### Requirement: Preserve song meaning across libraries
Export, import and re-export SHALL preserve portable identity and all supported musical and textual content, including section order and IDs, variants, slide boundaries, arrangements, default choice, attribution, song numbers and music metadata. A receiving library SHALL assign its own local identities.

#### Scenario: Two communities exchange a book
- **GIVEN** a song with two arrangements, a repeated chorus, an unused Polish verse, split slides, credits, key and capo
- **WHEN** a second library imports the book, restarts and re-exports it
- **THEN** the book name and ordered song documents are semantically equivalent to the original
- **AND** the unused verse remains searchable and each arrangement produces the same slide sequence

### Requirement: Resolve repeat imports without replacement
Before confirmation the library SHALL show additions, duplicates and conflicts. The same portable ID and equivalent payload SHALL count as a duplicate. Different content for that ID SHALL default to skip and allow explicit import as an independent copy with a fresh ID. Existing rows SHALL remain unchanged.

#### Scenario: Reimport through a different container
- **WHEN** an imported song arrives unchanged inside a new book alongside a different ID with the same title
- **THEN** the existing song is reused for book membership and the distinct ID is offered as an addition

#### Scenario: Recipient has changed a song
- **WHEN** the operator explicitly keeps the incoming version of a conflicting song as a copy
- **THEN** both versions remain accessible and re-export with distinct portable IDs

### Requirement: Commit only reviewed changes
The library SHALL commit confirmed songs, membership and search updates atomically. Cancellation, stale review or persistence failure SHALL preserve the previous library and index. Exchange SHALL leave Preview, Live, blackout and the queue unchanged.

#### Scenario: Review no longer matches storage
- **WHEN** a relevant record changes after review or an index write fails during confirmation
- **THEN** no part of the batch is committed and the operator can retry after a fresh review

#### Scenario: Operator cancels during a presentation
- **WHEN** the operator cancels the import review while a slide is live
- **THEN** no entries are added and the current presentation continues unchanged
