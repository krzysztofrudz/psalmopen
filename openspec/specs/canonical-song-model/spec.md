# canonical-song-model Specification

## Purpose

Preserve complete song definitions in the offline library and resolve the operator's chosen arrangement for Preview and Live playback.

## Requirements

### Requirement: Preserve song definitions independently of performance
The library SHALL retain every validated definition, its identity, explicit slide boundaries, source order, credits and supported metadata. Search SHALL include every lyric definition once. Multiple arrangements SHALL reference the same definitions without copying them.

#### Scenario: An unused verse and a repeated chorus
- **GIVEN** v1, c, v2 and v3 with order v1 c v2 c
- **WHEN** the song is saved, reopened and searched by text unique to v3
- **THEN** the song is found and v3 remains available
- **AND** the performance contains two distinct occurrences of c and no v3

#### Scenario: Multiple arrangements and language variants
- **WHEN** two variants share a source name and two arrangements select different definitions
- **THEN** each arrangement resolves its exact definition IDs and slide boundaries
- **AND** a missing selection with no valid default requires preparation before Play becomes available
- **AND** no automatic language merge or concatenation of orders occurs

#### Scenario: Retain attribution and private data
- **WHEN** the payload includes separate writing, translation and arrangement credits, a language or a capo
- **THEN** supported values survive storage and reload unchanged
- **AND** projection emits only the resolved lyric slide bodies

### Requirement: Validate structure and references offline
The application SHALL enforce the draft contract and semantic rules in Rust before persistence or presentation. It SHALL reject duplicate JSON members before mapping, unknown core fields, unsupported versions, unresolved references, invalid numeric tokens and ambiguous implicit orders.

#### Scenario: Duplicate IDs differ from repeated references
- **WHEN** two definitions or two arrangements use the same local ID in their respective collection
- **THEN** validation fails even if the remaining fields differ
- **AND** repeated references to one valid definition remain legal

#### Scenario: Invalid native payload
- **WHEN** a parsed payload has a missing order target, a missing default arrangement or only nonprojecting material
- **THEN** a diagnostic identifies the field and the library, FTS index and playback state remain unchanged

#### Scenario: Source documents use other formats
- **WHEN** the source adapter encounters a legacy syntax, unknown field or meaning it cannot represent
- **THEN** it distinguishes a supported transport repair from a semantic loss
- **AND** unresolved order or identity blocks automatic acceptance without discarding the original definitions

### Requirement: Resolve explicit operator intent by immutable occurrence
Rust SHALL bind a library occurrence to a complete playback identity and position. Direct Play SHALL remain independent of Preview selection. Preview publication SHALL use its selected snapshot. Each action SHALL preserve blackout and existing routes.

#### Scenario: P1 — Play an unselected repeated refrain
- **GIVEN** the long order v1 c v2 c with Preview on the first c
- **WHEN** the operator clicks the Play icon beside the second c
- **THEN** Live starts on the fourth occurrence and Next is unavailable
- **AND** Preview remains on the second occurrence
- **AND** eligible Enter, footer Play or Preview header Play subsequently publishes the second occurrence with v2 next

#### Scenario: P2 — Publish a retained Preview during a revision change
- **GIVEN** revision A shows c at index 1 and revision B has v1 at that index
- **WHEN** a valid A preview is published after B becomes current in the library
- **THEN** Live receives c from A and a freshly opened B row at index 1 publishes v1
- **AND** an expired snapshot or action overtaken by Stop cannot publish any replacement

#### Scenario: P3 — Current markers distinguish variants and revisions
- **GIVEN** a library occurrence is live and a row of the same song has the same numeric position
- **WHEN** revision, arrangement, occurrence or subslide differs
- **THEN** the row does not receive a current marker
- **AND** a matching visible row is marked independently of Preview selection and audience acknowledgement

#### Scenario: P4 — Preserve the queue and active output
- **WHEN** a stored arrangement changes while a queued copy or detached song is current
- **THEN** the queue keeps its snapshot and stable IDs, and the active deck, frame, delivery and blackout do not change
- **AND** fresh direct Play resolves the requested revision without reusing an older same-song deck

### Requirement: Bound materialization without blocking direct playback
The application SHALL apply the independent limits in the design before expanding or allocating a performance. A valid detached request SHALL remain available at full queue capacity. Arithmetic overflow or an exceeded limit SHALL fail atomically with an actionable diagnostic.

#### Scenario: B1 — Full queue
- **GIVEN** the queue has reached its slide limit or its byte budget
- **WHEN** an independently valid library song is played directly
- **THEN** playback succeeds without consulting free queue capacity, enqueueing, moving Preview or dropping existing queue content

#### Scenario: B2 — Bound repeated titles before cloning
- **WHEN** a new or legacy row has a one MiB title and 512 occurrences
- **THEN** it is rejected before creating any per-slide title copies
- **AND** a failed replacement leaves the current output intact

#### Scenario: B3 — Valid references exceed the expanded byte budget
- **GIVEN** one section repeated 512 times
- **WHEN** its UTF-8 body changes from 256 to 257 bytes
- **THEN** the first performance meets the 128 KiB text limit and the second exceeds it
- **AND** the new model refuses the oversized performance without substituting a one-slide source order

### Requirement: Migrate conservatively and preserve origin
The library SHALL migrate legacy rows and their search index atomically, maintain stable local identity and preserve independent personal copies. The initial model rollout SHALL keep the existing no-overwrite rule for repeat imports.

#### Scenario: Equal legacy occurrences
- **WHEN** a flat row contains two equal consecutive strings
- **THEN** migration yields distinct definitions playing in original order with their original text and attribution
- **AND** running the migration again introduces no duplicates or identity changes

#### Scenario: Failed migration or repeated source
- **WHEN** a database transaction fails before commit
- **THEN** the previous database, index and migration version remain recoverable together
- **AND** a later import of an existing source identity never overwrites that record or a personal copy

### Requirement: Isolate incompatible rows and permit recovery
The library SHALL distinguish review-only records from valid song payloads. A record validation failure SHALL NOT block normal access to other songs. No presentation command SHALL play or queue a review-only row directly by its library ID.

#### Scenario: M1 — Mixed library
- **GIVEN** three v1 records including one otherwise playable row with a 161-character title
- **WHEN** migration commits and the application reopens
- **THEN** two rows remain playable and the third is searchable as legacy_review with original values intact
- **AND** repeated searches do not trigger migration, and a corrected personal copy has a new ID

#### Scenario: M2 — Interrupted migration
- **WHEN** an index write fails after some rows were processed
- **THEN** all changes roll back and readable v1 rows remain accessible for bounded inspection and backup
- **AND** further queries do not retry migration until explicit retry or restart

#### Scenario: M3 — Foreign order rejected
- **GIVEN** B3 exceeds the expanded text budget while its definitions and raw record remain within limits
- **WHEN** the operator accepts preservation for review
- **THEN** search finds the definitions under order_review and the original 512 references remain exportable
- **AND** neither Rust nor the UI permits direct Play or queueing by row ID, or publication or queueing from an unconfirmed review Preview
- **AND** cancellation, repeated import or collision with an existing ready row cannot overwrite existing content

#### Scenario: M4 — A held song survives reindexing without a replacement order
- **GIVEN** a held foreign song with an omitted definition containing the word "Żółć" and a second valid arrangement
- **WHEN** the library reopens, rebuilds its index and the operator searches for "zolc"
- **THEN** exactly one matching song appears with its review status and rejection reason
- **AND** neither the valid alternative nor source order becomes an implicit playback choice
- **AND** an attempted direct command by row ID leaves Preview, Live, delivery, blackout and the queue unchanged

### Requirement: Bound every queue mutation and response
Every queue mutation SHALL charge the same budgets before cloning and commit atomically. IPC SHALL observe the serialized response limit in the design.

#### Scenario: B4 — Repeat and rehearsal
- **WHEN** a repeat would exceed the byte budget or only the final step of rehearsal would exceed it
- **THEN** the complete operation fails without changing queue rows, ID counters, Preview, Live or delivery
- **AND** an exact-fit candidate succeeds once

#### Scenario: B5 — Bootstrap and Preview
- **GIVEN** a full queue, a large Preview and strings that grow under JSON escaping
- **WHEN** bootstrap, refresh or an event needs more than 1 MiB on the wire
- **THEN** bounded pages or chunks keep each response including its envelope within 1 MiB
- **AND** a revision change prevents joining stale pages with fresh pages

### Requirement: Order Live intents across sources
Rust SHALL apply one generation check to all publication sources at commit.

#### Scenario: P5 — Late library read
- **WHEN** a pending library read completes after a later queue Play, draft Play, Preview publication, navigation or Stop
- **THEN** the older completion cannot replace or clear the newer result
- **AND** the same rule applies in reverse completion order and under blackout

#### Scenario: P6 — Late failure after a successful publication
- **GIVEN** a library request is waiting for storage
- **WHEN** a newer draft or queue action publishes successfully and the earlier read fails
- **THEN** no stale error, retry, frame update or marker change is emitted

### Requirement: Validate numeric spelling before parsing to values
The canonical wire reader SHALL enforce the raw integer rule in the contract before any numeric coercion.

#### Scenario: N1 — Equivalent values with different spelling
- **WHEN** capo is supplied as 0, 0.0 or 1e0
- **THEN** only 0 passes the raw token check in this set
- **AND** a plain integer outside the schema range fails structural validation

### Requirement: Resolve VideoPsalm sequence references
The VideoPsalm JSON importer SHALL treat a song's `Sequence` as explicit playback order. It SHALL preserve the source definitions and resolve every occurrence using the supported marker conventions before offering playback of the imported order. Preview, Live and queue copies SHALL agree on the resolved slides.

#### Scenario: VP1 — Repeat a single refrain
- **GIVEN** an untagged first verse without an ID, an untagged verse with numeric ID 2, one refrain with numeric Tag 1 and ID 0, and an unused verse with ID 3
- **WHEN** `Sequence` is `V1 C V2 C`
- **THEN** the performance uses source parts 1, 3, 2, 3, with separate positions for both refrains
- **AND** the unused verse remains searchable and the missing ID remains absent

#### Scenario: VP2 — Refrains already appear in the source
- **GIVEN** four source parts marked V1, C, V2, C with different text for the two C parts
- **WHEN** the explicit sequence matches the complete marker list position by position
- **THEN** each source part plays exactly once in its own position, including both distinct refrains
- **AND** identical text in those positions would also retain both definitions

#### Scenario: VP3 — Existing order conventions
- **WHEN** `Sequence` is absent
- **THEN** existing `VerseOrder` and `VerseSequence` resolution and rejection rules remain in force
- **AND** a song with no order fields plays its safe definitions in source order without inserting repetitions from tags

### Requirement: Isolate uncertain VideoPsalm performances
The importer SHALL classify a safe song with an invalid, ambiguous, conflicting, unsupported or over-budget explicit order as review-only. It SHALL never silently substitute source order or another arrangement. Unsafe or unretainable rows SHALL be rejected under the existing import limits.

#### Scenario: VP4 — Missing, repeated or unknown markers
- **WHEN** `Sequence` requests C without a matching refrain, V1 has two candidates for one position, or the sequence contains the unsupported token `V102`
- **THEN** the song requires review and all safe parts remain available for inspection
- **AND** repeated markers with no complete positional match cannot be resolved by guessing a language, combining slides or comparing text

#### Scenario: VP5 — Invalid and competing fields
- **WHEN** `Sequence` is null, empty, whitespace-only, a non-string or malformed, or another explicit order disagrees with it or cannot be resolved
- **THEN** the entire song requires review even if one field alone would produce a valid performance
- **AND** equivalent supported fields resolving to the same part indices yield a single performance

#### Scenario: VP6 — Expansion limits
- **WHEN** a single 256-byte refrain is referenced 512 times
- **THEN** the performance fits the reference and expanded text limits
- **AND** 513 references or 512 repetitions of a 257-byte refrain require review before expansion

#### Scenario: VP7 — Mixed import and repeat import
- **GIVEN** one ready song, one unresolved sequence and one row with no usable text
- **WHEN** the operator inspects the batch
- **THEN** the preview reports one ready, one review and one skipped row, with the offending field and a localized reason for review
- **AND** cancellation writes nothing and importing ready songs alone skips the held row
- **AND** explicit preservation keeps the held row searchable, blocked from direct playback by library ID and exportable with its original sequence and tags after restart
- **AND** repeated import cannot overwrite any existing source or personal copy, including songs imported before sequence support

### Requirement: Distinguish VideoPsalm metadata warnings from playback failures
The importer SHALL preserve supported musical metadata without projecting it. It SHALL distinguish unsupported field occurrences from song counts and order failures, and SHALL report any omitted musical values without fabricating replacements.

#### Scenario: VP8 — Supported metadata
- **WHEN** a playable song supplies `Key` as `Cm` and `Capo` as the integer `1`
- **THEN** both values survive canonical storage and reload without changing the slide bodies
- **AND** consumed order, tag and musical fields do not count as unmapped

#### Scenario: VP9 — Unsupported metadata
- **WHEN** a valid performance carries `Capo` equal to `-2`, `1.0` or `1e0`, or unsupported style and timing fields
- **THEN** unsupported values are omitted with bounded field warnings and the performance remains playable
- **AND** the operator can distinguish the number of unmapped field occurrences from songs skipped or held for review

### Requirement: Preview held orders and require explicit acceptance of available parts
The operator SHALL be able to preview the available parts of an `order_review` song in source order, subject to the existing presentation limits. Rust SHALL block publication and enqueueing from this Preview until the operator explicitly accepts its current revision. Acceptance SHALL authorize only that Preview snapshot, preserve the selected part and leave the stored row and original export unchanged.

#### Scenario: Approve the current review Preview
- **GIVEN** a held song with three available parts and an unresolved explicit order
- **WHEN** the operator previews the second part and selects **Use available parts**
- **THEN** confirmation leaves Preview on the second part and leaves Live and the queue unchanged
- **AND** a separate Play publishes the selected part, while a separate Plus appends all three parts as one queue entry in source order
- **AND** replacing the Preview invalidates its confirmation for further publication or enqueueing without changing any existing queue copy or active output
- **AND** a stale confirmation request cannot authorize a different Preview

### Requirement: Hide recognized VideoPsalm inline formatting in displayed text
The application SHALL remove recognized VideoPsalm inline formatting markers when displaying imported parts in inspection, Preview, Live, queue and editor reads, including playback and editor reads of migrated legacy songs. It SHALL preserve surrounding text, unknown tags and literal brackets, and SHALL leave stored originals and personal text unchanged.

#### Scenario: Render imported text without size and italic markers
- **GIVEN** a VideoPsalm part containing `<s846>` and `</s>` size markers and `<i>` and `</i>` italic markers
- **WHEN** the operator inspects the part, previews it or reads it for Live, queueing or editing
- **THEN** those markers are absent from the displayed text
- **AND** original export of a retained review row still contains the original markers

### Requirement: Select song Preview independently of display discovery
The operator SHALL be able to select a queued slide, stored song occurrence or eligible review part offline even when screen discovery fails or no output is assigned. Authorized Preview selections SHALL take precedence in IPC admission order, regardless of when work starts or finishes. Only the current request SHALL commit. Preview alone SHALL preserve Live, blackout, delivery, the queue and stored data.

#### Scenario: Inspect a held order without an output
- **GIVEN** screen discovery is unavailable and a held song has two safe parts
- **WHEN** the operator opens its review Preview and selects the second part
- **THEN** the second part is available locally without creating or assigning an output
- **AND** publication and enqueueing from that Preview remain blocked until explicit acceptance of its current revision

#### Scenario: The earlier request starts work last
- **GIVEN** a stored or review song request A is admitted before a valid Preview selection B
- **WHEN** B commits before A starts its asynchronous work
- **THEN** A returns no selection and cannot replace B, advance its revision or surface an obsolete error
- **AND** B retains its selected occurrence and any snapshot authorization

#### Scenario: A queue selection supersedes a pending song read
- **WHEN** a queued slide is selected while a stored or review song read is outstanding and the earlier read later succeeds or fails
- **THEN** the selected queue identity and Preview revision remain current
- **AND** the superseded request returns no selection and causes no stale error or publication

#### Scenario: Reject an invalid selection without a fallback
- **WHEN** the requested occurrence has an expired snapshot, a stale review revision or a missing queue ID
- **THEN** the selection fails and the last committed Preview and its revision remain unchanged
- **AND** no other occurrence is selected or authorized in its place

### Requirement: Save local recovery data without overwriting files
Original export and library backup SHALL publish a complete file only if the selected destination is vacant at publication. Backup SHALL fail if a SQLite sidecar is detected or its absence cannot be verified. Neither writing nor cleanup SHALL modify or remove a competing file. Cancellation SHALL return false, successful publication SHALL return true, and failure to guarantee exclusive publication SHALL report an error. Cleanup SHALL target only work files owned by the operation.

#### Scenario: Cancel or choose an existing destination
- **WHEN** the operator cancels either save operation
- **THEN** no output is created and the library is unchanged
- **AND** choosing an existing file on retry fails without changing its contents

#### Scenario: A vacant backup name has a conflicting SQLite sidecar
- **GIVEN** `backup.sqlite` is absent but `backup.sqlite-wal`, `backup.sqlite-shm` or `backup.sqlite-journal` exists at the initial or final destination check
- **WHEN** the operator attempts to save the library backup as `backup.sqlite`
- **THEN** the operation reports an error and no database is published at that path
- **AND** all existing sidecars retain their names and bytes, and the source library remains unchanged

#### Scenario: The destination is replaced during backup
- **GIVEN** a backup is in progress and another writer puts a file at the selected path and replaces it with a different file
- **WHEN** the backup reaches publication or fails during a later step
- **THEN** the operation reports failure and the replacement remains present with its original bytes
- **AND** cleanup leaves the replacement and the source database untouched

#### Scenario: Fail before publication
- **GIVEN** the selected path is vacant and owned work files can be removed
- **WHEN** writing or flushing an original fails or a backup cannot finish
- **THEN** the operation reports failure, removes its work files and leaves the destination vacant and the source intact
- **AND** the operator can explicitly retry with a new destination

#### Scenario: Exclusive publication is unavailable
- **WHEN** the destination filesystem cannot safely publish a new file without replacement
- **THEN** the save fails without exposing a partial result or overwriting another file

### Requirement: Preserve original bytes and database consistency in recovery copies
The application SHALL export retained originals without display transformations and back up a consistent local database preserving its schema version, rows and existing search index state, including an absent index. Readable recovery SHALL permit these operations without rebuilding the index, retrying migration or enabling writes to the source.

#### Scenario: Export a retained original
- **WHEN** the operator exports an `order_review` song after inspecting or accepting its available parts
- **THEN** the exported bytes match the retained source fragment including sequence and formatting markers
- **AND** export of a ready song as a review original is rejected

#### Scenario: Recover legacy data after interrupted migration
- **GIVEN** the previous database is readable in recovery and has a working full-text index
- **WHEN** the operator exports a legacy row and creates a backup
- **THEN** the legacy export preserves field types and original bytes in the existing hexadecimal JSON format
- **AND** the backup reopens at the source schema version with matching rows and indexed search results while the source stays in recovery

#### Scenario: Back up a readable library without a full-text index
- **GIVEN** a recovery database without a full-text index contains song number 9 titled "Łaska i żółć"
- **WHEN** the operator backs it up and the copy is opened for read-only recovery
- **THEN** the copy retains the source schema version and rows with the index still absent
- **AND** fallback searches for "laska", "zolc" and "9" find the same song in both databases without repairing either

#### Scenario: No readable recovery database
- **WHEN** an export or backup is requested with a new destination and the recovery database cannot be read
- **THEN** the operation fails without creating an output file or modifying the source
