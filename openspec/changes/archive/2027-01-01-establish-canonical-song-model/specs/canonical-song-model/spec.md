# Canonical song model

## ADDED Requirements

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
The library SHALL distinguish review-only records from valid song payloads. A record validation failure SHALL NOT block normal access to other songs. No presentation command SHALL play or queue a review-only row.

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
- **AND** neither Rust nor the UI permits Play, Preview publication or enqueueing from that row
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
