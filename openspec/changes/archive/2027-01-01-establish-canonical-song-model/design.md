# Design · internal draft 1

## Context

Baseline: PsalmOpen develop at [ed738def](https://github.com/krzysztofrudz/psalmopen/tree/ed738def752eb92d105d85d33f9984b59b32956f). The accepted research revision 2 establishes the evidence and unknowns. This proposal resolves its remaining review points. It complements the active offline library and direct playback proposals. No consolidated capability is rewritten here.

## Goals / Non-Goals

One Rust-owned model must support manual text, old library rows and the known VideoPsalm subset. Preserve content while keeping the existing fast operator path. Design for future adapters without building an importer framework. Exclude source replacement, a three-way merge, public import/export of this draft, new XML parsers, remote schema loading, a chord editor, media playback and a new arrangement editor.

## Decisions

### 1. Four decisions from the second review

| Point | Required behavior | Evidence or acceptance |
|---|---|---|
| Part Play | Use the occurrence addressed by the clicked row in its displayed snapshot. Leave the working Preview selected where it was. Enter, footer Play and the Preview header publish the selected occurrence. | P1 and P2 |
| Capacity | Queue storage and materialization have a separate allowance. Reserve independent working space for direct Live, including a replacement while the old frame is retained. | B1 and B2 |
| Current markers | Compare the complete resolved playback identity and the exact occurrence. Distinguish two occurrences of the same refrain and two revisions of the same song. | P3 and P4 |
| Existing parser | A structurally valid order may still fall back to source order when its expanded text exceeds 128 KiB. Preserve definitions but reject an oversized performance explicitly in the new path. | B3 |

The baseline [ordered_verses](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/import.rs#L129-L171) required a nonempty sequence of at most 512 references, unique resolution of every referenced ID and at most 128 KiB of **expanded** UTF-8 verse text. Otherwise it returned the source parts, flagging a nonempty failed sequence. The caller separately applied 128 KiB to the returned text. A Rust characterization test run against the baseline confirmed that a 257-byte section referenced 512 times imported as one part.

### 2. Content, origin and revision

The [draft schema](contract/song.schema.json) describes a single song payload. SQLite owns the local identity, a monotonic content revision and the active playback choice. The application owns selection and presentation tokens. Never trust a source file to provide these values. Content revision changes when supported content or arrangements change. A choice between existing arrangements changes playback identity without editing content. Migration and model versions are independent.

Keep sections in definition order with unique document-local IDs. Preserve variant attributes and explicit slide boundaries. A repeated arrangement reference creates new occurrences of the same definition. The source reference is opaque and can repeat across languages or kinds. Resolve foreign order names before admitting a document. Never guess a role by title or identical text. A confirmed match may retain identity. Ambiguous source mappings require review. Personal copies have a separate origin, even with matching text.

Store optional musical and attribution metadata separately. Never extract annotations by removing arbitrary bracketed text. An adapter that cannot distinguish notation from text reports the uncertainty before acceptance. No inferred language or author role. An unsupported loss must be visible to the operator.

### 3. Resolution and display

Validate every arrangement, including unused alternatives. Empty arrangements mean source order only for unambiguous single-variant lyrics. A sole arrangement is implicit. Otherwise use a valid saved choice, then the explicit default. No default and several choices means selection required. During preparation keep unresolved material out of playable results until resolved. Never prompt for an arrangement inside a Play action. Recheck a saved choice when the revision changes.

An arrangement already references exact variant IDs. Instrument markers stay in the document and generate no audience slide. An arrangement without a projected slide fails semantic validation. Each lyric reference emits its slides in stored order. Track the zero-based order position and within-section slide index. Omitting an instrument does not renumber the original order positions. Search indexes all lyric definitions once, including unused ones. Selecting a search hit never silently changes the arrangement to include a hit.

A library playback identity consists of local song ID, content revision and effective arrangement ID (or a distinct implicit-order value) with variants already resolved by that arrangement. An occurrence adds order position and slide index. Separate generation tokens guard asynchronous operations. Token equality alone cannot determine current markers across two views. A fresh request for the same resolved identity may show the same marker. Queue copies keep their own stable slide IDs.

| Gesture | Address used by Rust |
|---|---|
| Library result Play | Fresh current playable identity, first projected occurrence |
| Library part Play | Clicked occurrence within its bound snapshot, independent of Preview selection |
| Publish Preview, eligible Enter, footer Play | Selected occurrence in the visible working snapshot |
| Queue Play | Existing stable queue occurrence or first included item of an entry |

A stale row request lacking its bound snapshot fails safely. Retain the current audience, Preview selection, queue, draft and blackout. A valid older Preview can still publish exactly what it displays. A fresh result Play cannot reuse a detached deck from another revision. Ignore delayed reads superseded by Stop or a newer request. Preserve the existing distinction between local playback and acknowledged audience delivery.

The operator commands distinguish a fresh library play, a part addressed by the Preview snapshot token, and publication of the selected Preview revision. A part click leaves Preview selection unchanged. Rust reports the live library identity and authored coordinates; the operator only marks the index in a matching immutable performance. An unresolved row offers preparation before any playback action. When choices have the same name after HTML whitespace normalization, the picker includes their IDs to distinguish them. Saving that choice does not rewrite the content revision or replace an existing queue, Preview or Live snapshot.

### 4. Limits and resource separation

Check counts and UTF-8 lengths with overflow-safe arithmetic before allocating slides, expanding order references, indexing or serializing large responses. Use the same guards for new imports, old rows and previews. These are proposed logical payload ceilings. Profile actual allocations, temporary copies and IPC peaks before locking values.

| Scope | Proposed maximum |
|---|---|
| Input and parsing | 8 MiB per file, nesting depth 32. Bound parser collection sizes before allocating them. |
| Trimmed title | 160 Unicode scalars and 640 UTF-8 bytes. Reject blank titles. |
| One document | 128 KiB of definition text across all lyric slides including unused ones. 64 KiB of remaining string values including each ID, reference, credit and source value. |
| Arrangement | 512 explicit references. 128 KiB of expanded lyric text and 5,000 projected slides per performance. Source-order legacy rows have no explicit reference array and retain the same text and slide limits. |
| Materialized song | 8 MiB of slide string payload including repeated names, numbered titles, separators and bodies. |
| Queue | 5,000 slides and 32 MiB retained queue payload. Reject an append atomically before allocating the candidate if it would exceed either. |
| Direct Live and Preview | Each has its own independent 8 MiB active allowance and 8 MiB candidate allowance. Serialize replacements per lane and release superseded work. Keep an existing active frame until the replacement succeeds. |
| Import staging | Separate 32 MiB maximum. Stream or page summaries, never expand every song at once. |

The old proposed shared 32 MiB limit is retired. Queue admission cannot consume the allowance required to play a valid song. Do not copy the full queue to process a detached action. A system allocation failure must preserve state. The logical budgets do not guarantee a process RSS ceiling. Batch and parser failures discard staged changes. Never truncate a title, substitute source order for a failed explicit arrangement or drop repeated slides to fit.

Group 1 bounds the current v1 paths. The importer checks decoded lengths on borrowed JSON tokens before allocating text, stages references into bounded definitions and flattens one validated performance at a time for the existing database. A reservation failure aborts the batch. It reports rejected explicit orders without writing those rows; the input file remains the source of the rejected data until review storage exists. Legacy reads use the bundled SQLite's `octet_length` on bare columns, and listings sort by the bounded title projection. Legacy rows remain unchanged.

Queue and library Preview pages have separate revisions; Live navigation changes neither, and refreshing one stream can reuse the other's pages when its revision still matches. Wire sizing includes JSON escaping, Tauri's additional backslash and apostrophe escaping for the `postMessage` callback, and space for the outer envelope. An admitted slide by itself fits within that budget, so pages preserve whole slides.

The isolated regression test on bundled SQLite 3.55.0 measured 20,480 bytes of additional allocator peak for a legacy read and 115,056 bytes for a listing with an 8 MiB title. Controlled reservation failures on the second song leave both the library and FTS empty. The B5 test measures the complete callback string produced by the fallback encoding rules; it does not exercise native WebView fallback delivery.

The editor checks the trimmed title in linear time without copying it: it counts up to 160 Unicode scalars from the first non-whitespace scalar and searches the remainder for non-whitespace content.

### 5. Storage and rollout

Use one authoritative versioned payload per new or migrated song with a local revision and indexed lookup fields. Choose the simplest storage consistent with the existing rusqlite schema. Generate FTS rows from the same validated definitions in one transaction. Typed IPC stays generated from Rust. Keep IPC responses bounded and avoid sending the entire library.

For legacy flat rows preserve the row ID, title, source key, book, number, authors, composer, copyright, CCLI and every playable string in order. Preserve existing source-key uniqueness and duplicate protection. Map each occurrence to a new section, including equal strings. Leave arrangements empty. Retain linkage columns separately when provenance is uncertain. Do not fabricate original IDs or omitted verses. Classify unsupported rows individually as described below. A transaction failure rolls back schema, data, FTS and version together. Never silently recreate the database.

Keep imported records read-only and preserve the current conflict-skip policy. Source correction UI, identity reconciliation and actual replacement belong to phase 3. Test revision transitions with controlled data. Do not enable replacement until P1–P4 and B1–B3 pass.

### 6. Recovery states and migration

The v1 initializer runs before library operations. Hold the migration lock, recheck user_version and migrate once inside one immediate transaction. Keep a single library row per source identity, tagged by state. The draft schema applies only to admitted canonical payloads. Storage states and rejected input are outside that contract.

| State | Stored content | Access |
|---|---|---|
| ready | Validated canonical payload and local revision | Search and existing actions once a choice is resolved |
| legacy_review | Original v1 fields intact under the same row ID, reason and field path | Search, inspect bounded text, export original or create a corrected personal copy |
| order_review | Bounded original source row including the rejected order, safe definition texts and reason | Search and inspect definitions, export original or make a separate corrected personal copy |

Classify each row before advancing the database version. A record-level validation error, including a 161-character title, produces legacy_review. Keep original values in place without materializing oversized blobs in memory. Use bounded SQL projections for listings. Index bounded title and safe definition text only. If text is unreadable, list by ID and reason in the review filter. Finish migration of all other rows, rebuild FTS and set user_version=2 last. On reopen dispatch v2 directly, with no attempt to reconvert flagged rows. Never expose unbounded titles to IPC. The display excerpt is labelled and never substituted for stored text.

A database, disk or index failure is a transaction error. Roll back and latch a recovery state per database instead of retrying on each query. If the intact v1 database is readable, provide read-only bounded search, inspection and backup through a dedicated path bypassing the failing initializer. Disable writes and playback of unvalidated records. Offer explicit Retry after remediation. On restart allow one guarded attempt. If even reads fail, report the database path and recovery error without deleting the database.

### 7. Failed arrangements at the foreign input boundary

A recognized foreign row with safe definitions but an oversized or unresolved explicit order must never enter the canonical model as a playable source-order song. Show the reason, offending arrangement and counts. On explicit acceptance of the review item persist order_review and its FTS entry atomically. Preserve the original source fragment including order tokens, repetitions, ordering and other arrangements. Keep the entire song on hold even if a different alternative is valid. Cancellation writes nothing. Reject unsafe, unparseable or over-budget data without staging it in storage. Strict canonical documents with invalid orders still fail validation outright.

Use the input and staging budgets for raw recovery data. Reimport of the same scoped source never duplicates or replaces an existing record, including flagged rows. Offer inspection of the incoming difference. Never downgrade an existing ready row on failed reimport. A future linked repair needs its own proposal.

Review is a durable state, independent of the selected arrangement. Never encode a rejected order as an empty arrangements array, a null default or a substitute order. Persist the rejection code and source field path with the original fragment. Rebuilding FTS after restart must index each safe definition once, including sections absent from the rejected order. Reuse normal title, number and Polish diacritic matching. Do not index repeated occurrences, raw JSON or diagnostic messages. A hit carries its state and reason into the operator list, with no playable target.

In either review state, show a localized reason in search. Disable Preview publication, direct Live and Queue in the UI and Rust command handlers. Allow bounded, operator-only inspection. To recover, offer a new independent personal draft from safe definitions after explicit selection of parts and order. Require a compliant title and all normal validation. A successful save creates a new ready ID. Retain the original for export. No implicit playback, overwriting or automatic source-order substitution.

Group 3 migrates v1 in one immediate SQLite transaction. Ready rows keep their local ID and scoped lookup fields, store a single authoritative validated draft payload and start at content revision 1. The `song_data` table stores payloads and review diagnostics by row ID without rewriting the original v1 rows. Review rows have no playable payload. Rebuilding search recomputes lyrics from canonical definitions or safe review parts without reinterpreting a rejected order. A failed initialization latches the original v1 database in read-only mode; if its old index cannot be read, bounded title and number lookup folds both the stored values and queries for Polish case and accents.

The VideoPsalm adapter still accepts the existing single `VerseOrder` or `VerseSequence` convention. Conflicting alternatives, an invalid explicitly supplied order (including null), and recognized alternative-order field names are held for review rather than inferred. Other unmapped fields are reported as warnings. Duplicate decoded JSON keys abort the entire file before staging, including after legacy transport normalization. Numeric source identifiers retain their original spelling. Import staging is in memory; confirmation can accept the ready rows alone or also keep review rows. An operator view restored after a WebView reload can recover that pending import and accept or cancel it. Source collisions skip the existing row. The inspection view can show incoming definitions beside the existing record. Review export streams either the original VideoPsalm fragment (including legacy syntax) or a lossless hex envelope of the v1 column bytes and types.

Exports and database backups require a native save dialog and create a new destination file. Rust uses Tauri's dialog plugin 2.7.0 (MIT or Apache-2.0) without adding renderer file permissions; Linux uses the XDG desktop portal to avoid a GTK version conflict. SQLite backup, incremental BLOB I/O and the read-only search function use features of the already pinned rusqlite package.

When an incoming numeric song ID would have produced a different source key in v1, import also checks that historical spelling within the same book, against migrated rows only. A match through that spelling is ambiguous because v1 discarded the original numeric token. The operator can inspect the candidate and the existing record; confirmation skips the candidate without creating a row or changing the existing one. The historical spelling is never used in a new payload or to resolve verse references.

Persistent M1–M4 regression tests cover a mixed v1 database, rollback on a simulated SQLite full error, byte-for-byte import cancellation, explicit retry, backup, raw record export and independent personal copies. An isolated test measured the full migration on bundled SQLite 3.55.0: the allocator peaked 130,720 bytes above baseline for a 1 KiB title, 151,200 bytes for 8 MiB and 179,872 bytes for 16 MiB. The macOS package built successfully. Native WebView reload, save-dialog interaction and physical output were not exercised.

### 8. Admission, responses and ordering

Preflight all queue writes including Repeat before clone, manual text, Scripture, imported song append and rehearsal. Stage the complete rehearsal as one candidate, including all seven current slides, costs and checked IDs. Commit once. Failure at any step consumes no IDs and emits no partial state. Move operations must not copy all slide bodies as scratch space.

Proposed transport ceiling: 1 MiB per serialized UTF-8 response or event including envelope and escaping. Count with a bounded writer before sending. Apply to bootstrap, refresh, Preview, events, errors and export commands. Send summaries and versioned pages, never clone a full deck to build them. A single oversized item uses bounded chunks on scalar boundaries, reassembled under the applicable payload budget. Keep one page in flight per stream. Restart on revision mismatch and never combine pages from distinct revisions. Export legacy data by streaming to a user-selected file. A full queue cannot prevent a detached action or force a full bootstrap copy.

Use one monotonic Rust publication generation across library, queue, draft, Preview publication, navigation and Stop. Allocate it at intent acceptance before awaiting work. Recheck it and the bound target at final commit. A newer accepted intent invalidates all older pending publications even if the newer one later fails. Preview-only navigation and search do not publish. Blackout is orthogonal and must use the current mask at commit. A stale completion changes no marker, frame, delivery state or error banner. Check the generation on both success and failure paths before committing on the serialized presentation owner. A stale completion must never clear a newer pending request.

The synchronous Tauri invoke handler assigns the generation after IPC authorization and before scheduling asynchronous work. Admission order therefore does not depend on which worker starts first. A deterministic test admits Play then Stop and runs Stop first on the Tauri async runtime; the delayed Play cannot publish. This verifies runtime scheduling after invoke dispatch, not native WebView transport.

The Rust P1–P6 regressions cover repeated refrains, retained and expired previews, revision and arrangement changes, authored subslides, a masked replacement and superseded success and failure. Frontend tests cover the distinct IPC actions, marker matching and duplicate arrangement labels. The queue page revision and Preview page revision are independent of Live navigation.

## Risks / Trade-offs

The draft favors a small set of explicit structures. Unsupported foreign semantics require a warning. An unsupported legacy row remains recoverable and never prevents access to the rest of the library. For production release, measure memory on representative machines and verify real application exports. The next adapter must determine how the community installation actually represents songbooks and multiple orders.

Group 5 records the native operator checks, full-queue IPC and memory measurements,
and remaining platform and export gaps in the
[desktop verification report](../../../../docs/DESKTOP-VERIFICATION.md#canonical-song-model--group-5-2027-01-01).
