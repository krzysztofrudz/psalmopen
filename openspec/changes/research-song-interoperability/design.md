# Decision record · review revision 2

**Proposed on 31 December 2026.** Start with plain-text VideoPsalm songbooks. Use OpenLyrics from OpenLP as an independent second check. Keep OpenSong as a comparison case. Defer a public file format until both paths have been tested.

## Context

The library needs all four definitions v1, c, v2 and v3. One arrangement may play v1 c v2 c. Search must still find v3. A later source correction to c should affect both occurrences in newly opened material. The operator must be able to finish the current presentation exactly as prepared.

At the [reviewed revision](research.md) reimport skips existing rows and the editor saves a personal copy. Replacing an imported record would introduce a new risk to active playback. **Gate replacement on revision-safe publication and bounded allocation.** The title limit is independently useful in the existing importer.

## Goals / Non-Goals

Preserve editable content, make omissions visible and allow a safe second import offline. Rust owns validation and transactions. Leave display styles, audio, archives, agendas, synchronization, direct OpenLP database access, in-place editing of imported records and a generic plug-in system outside this change.

## Decisions for the next change

### 1. Definitions, arrangements and identity

- Preserve all definitions in source order, including unused sections. Keep line boundaries, optional source ID, role, language, transliteration and kind (lyrics or instrument). Text equality never proves identity.
- Preserve zero or more arrangements with separate ordered references into the same definitions. Keep names and explicit default selection if supplied. No order means source order for a simple monolingual song. Multiple orders without a clear selection require an operator choice. Never concatenate alternatives. An arrangement selected for one queue entry remains local to that entry.
- Scope source song IDs to format and known source book. A filename, book title, number, CCLI, title or timestamp alone cannot establish identity. Treat absent, duplicated or unstable song IDs as a review case. Keep personal copies in a separate origin scope.
- For existing sections, carry local identity across revisions only with a unique, trustworthy mapping of source ID and variant. Where an ID is absent, do not match by position or similar text. Rebuild the incoming definitions with fresh revision-local IDs and resolve their own references together. Show any displaced local links for review. Block automatic replacement if references or retained local arrangements cannot be mapped safely. An explicit import as a separate copy remains possible.
- For OpenLyrics, resolve by kind, name and selected language/transliteration variant. Preserve unspecified language separately. A token that could address different kinds or multiple unresolved variants requires disambiguation. Never choose by file order. Keep the affected arrangement unavailable for publication until resolved.
- Search definitions once. Expand a selected arrangement into occurrences only at the presentation boundary. Treat invalid references as errors in native documents. For an ambiguous foreign order, offer a clearly marked source-order preview only where it is safe, and require explicit acceptance.

### 2. Publishing exactly what was previewed

Rust owns the immutable, bounded preview snapshot and returns a generation token. Bind each library snapshot to song identity, content revision, selected arrangement and language policy. Identify a repeated occurrence by its index **within that snapshot**.

| Operator action | Required result after accepting a new revision |
|---|---|
| Keep Preview open | Preserve its content and selected occurrence. Mark it as an earlier version and offer reload. |
| Publish Preview, including Enter and a preview-row action | Publish only the selected occurrence from the displayed snapshot. A missing or superseded token fails safely with a refresh prompt. Never reinterpret its index against the current row. |
| Reopen from library or use direct Live | Resolve the newly selected current revision. Never reuse detached playback based on song ID alone. Reject stale row-specific actions if the revision changed while resolving them. |
| Continue Live or navigate an existing queue | Keep the original material, order, cursor and blackout. A library update alone causes no audience event. |
| Receive an old async result | Check operation generation and the requested snapshot or revision before commit. Ignore superseded results, including those overtaken by Stop. |

Opening the same song, index and a different revision must refresh Preview. A stale Preview may remain visible until explicitly replaced. Never let a revision update lift blackout. Do not retain an unbounded history of detached snapshots.

### 3. Reimport while imported rows are read-only

Use a scoped identity plus a comparison of the supported content, including metadata, definitions, line boundaries, variants, arrangements and order. Normalize transport-only BOM and CRLF differences. Keep accents, case, punctuation and meaningful spaces. Show unsupported-field losses separately. The search index and VersionDate cannot establish equality.

| Match | Preview | Default |
|---|---|---|
| New, no plausible collision | New | Offer to add |
| Clear origin and same content | Unchanged | Skip without creating a row |
| Clear origin and different content | Source correction | Show differences, require acceptance |
| Legacy, ambiguous identity or unresolved mapping | Needs review | Keep existing data |

Personal copies do not participate in automatic source matching. Do not add a three-way merge engine now. Recheck the local revision inside the write transaction. Commit the selected song, definitions, arrangements, search rows and provenance together. Cancellation, stale comparison or failed writes leave them unchanged. Absence from the input never means deletion.

**Future in-place editing only.** If the application later stores a last accepted source baseline B, compare incoming I and linked local L. When I = L and both differ from B, advance B to I atomically on acceptance without rewriting the content or changing the playback revision. When I = B, retain local edits. When L = B, offer the source correction. Divergent changes require review. Missing B requires review before replacing differing content. A cancelled operation never advances B.

### 4. Allocation limits

These are proposed initial policy values for measurement in phase 2. They describe logical UTF-8 payloads, not measured process memory.

| Scope | Preflight before materialization |
|---|---|
| Input | Retain 8 MiB per file. Bound parser depth and item counts. Reject duplicate keys before mapping. |
| Title | Apply the manual limit of 160 Unicode scalar values after trimming, plus 640 UTF-8 bytes. Reject empty or oversized titles. Check imported and legacy stored rows before slide generation. Never truncate silently. |
| Definitions and metadata | At most 128 KiB summed text across all definitions, including unused ones. Proposed 64 KiB per song for metadata including identifiers and credits. Bound shared book data once and account for every copy. |
| Arrangements | At most 512 explicit references per order. Count nested repeats with checked arithmetic before expansion. Bound each resolved performance to 128 KiB of lyrics and 5,000 slides including split lines. Preserve the existing queue count limit. |
| Expanded payload | Proposed 8 MiB per materialized song and 32 MiB for aggregate retained slide strings across queue, Preview and detached Live including a pending replacement. Account for text, repeated names, formatted titles, suffixes and transient copies. Count shared storage once only if actually shared. Reject overflow or excess before cloning, state changes or audience delivery. |
| Batch | Stream or cap staged records and preview summaries. Proposed 32 MiB total staged payload including repeated metadata. Never expand all arrangements of every song for the import preview. |

Profile peak allocations including IPC serialization separately before fixing these thresholds. Provide an actionable error without echoing oversized fields. Invalid rows are reported. A fatal file or batch limit leaves the library unchanged.

### 5. Format validation

Use bounded source adapters, semantic validation in Rust and local JSON Schema Draft 2020-12 for future native JSON. Separate schema ID, document version and SQLite migrations. See [field policy](research.md#schema-boundary). Test positive and negative examples at both structural and semantic layers.

## Risks / Trade-offs

Legacy flat rows cannot recover omitted sections. Preserve each occurrence separately during migration. An original songbook may allow a reviewed repair. Revision-safe publication and allocation checks must precede enabling replacements. Restrict support claims to tested formats and versions.

## Open questions

Verify the community file type, application version, identifier stability and how multiple arrangements are encoded. Test an actual OpenLP export and reimport before publishing a format. Record every mismatch, repair and operator warning. [Verification plan](verification.md).
