# Design

## Context

The existing Rust parser repairs legacy JSON syntax, checks duplicate decoded keys, stages bounded source rows and resolves `VerseOrder` and `VerseSequence` against literal IDs. `Sequence` and verse `Tag` currently reach the generic warning list. The adapter creates one canonical section per retained part and an optional order of section references.

Read-only baseline from three local UTF-8 JSON files, before this change. Counts describe the parser before database conflicts. The working book and recycle folder were excluded.

| Book | Rows | Staged | Sequence present | Token count differs from nonblank parts | Unmapped fields |
|---|---:|---:|---:|---:|---:|
| Nowa Pieśń | 475 | 475 | 399 | 31 | 2375 |
| Śpiewnik Pielgrzyma | 236 | 235 | 231 | 14 | 1598 |
| Śpiewnik angielsko-polski | 285 | 285 | 229 | 85 | 1372 |

One skipped row had no nonblank parts. None of the three books supplied `VerseOrder` or `VerseSequence`. The 130 count differences are investigation signals: one reference can correspond to several slides, and repetitions can already appear in the source. Equal counts alone also cannot establish a match. These files provide structural evidence, with no reference playback captured from VideoPsalm.

## Goals / Non-Goals

**Goals:** Resolve the evidenced subset deterministically, expose uncertain decisions before confirmation, reuse existing recovery and limits, and keep the import offline.

**Non-Goals:** General VideoPsalm format certification, guessing slide groups or translations, changing the canonical wire format, reopening previously imported sources for replacement, ZIP/VPC support, style rendering, timing, media and transposition.

## Decisions

### 1. Build a bounded marker list before resolving `Sequence`

In `src-tauri/src/library/import.rs`, distinguish absent fields from explicit nulls using borrowed raw tokens. Preserve original source positions and exact ID spelling separately from derived markers. Use the same input, duplicate-key and depth checks for strict and repaired input. A simple alias to `VerseOrder` cannot represent repeated numeric zero IDs or missing initial IDs.

For songs with `Sequence`, accept uppercase tokens separated by ASCII whitespace. Start with `V1` through `V9` and `C`, the ordinary tokens observed across the three files. Treat this as a local compatibility rule:

- An untagged part with a plain numeric ID 1–9 supplies the corresponding verse marker. An untagged part with **absent** ID is a V1 candidate only at the start of the source; multiple untagged missing IDs make the mapping uncertain. Never write an inferred ID into `sourceId`.
- Numeric `Tag: 1` with numeric `ID: 0` supplies C. Missing, null, quoted or differently encoded values do not qualify for this convention. Unknown marker combinations, blank parts affecting the mapping and unsupported tokens require review. Do not equate `V102` with verse 102 or assume it denotes `Tag: 1, ID: 2`.
- If every token matches its corresponding part marker and lengths agree, use each part once in position. Otherwise require every referenced marker to have exactly one candidate, and use that index for each occurrence. Preserve all unused definitions. Never deduplicate by lyric equality. For example, `[V1,C,V2,C]` with two stored refrains stays four parts; `[V1,V2,C]` with that sequence resolves to `[1,3,2,3]` (one-based).
- For each coexisting supported order field resolve independently with its own grammar. Require identical index lists; any unsupported alternative, failure or disagreement holds the entire song. Without `Sequence`, preserve existing literal-ID and no-order paths, including their handling of unsupported alternatives.

Charge decoded tokens and markers to the existing budgets as they are read. Check the 512-reference, 128 KiB expanded UTF-8, slide and materialization ceilings before allocating repeated text. Retain the 8 MiB input, 64 KiB metadata and 32 MiB staging limits. Use bounded indices and checked arithmetic. Unsafe definitions and allocation failures follow existing rejection and batch rollback rules.

### 2. Keep the existing storage and recovery contract

Pass resolved indices to `library/adapt.rs`; use distinct local section IDs for distinct source parts. Reuse canonical resolution, indexing and the existing `order_review` path. Preserve the original source fragment including legacy syntax for held rows. Assign the actual offending field and a bounded reason. The operator can inspect definitions, preserve a held song, export it or make an independent corrected copy. Keep source keys, transaction boundaries, FTS and collision checks unchanged.

### 3. Separate metadata loss from order failures

Map nonblank `Key` strings of up to 32 Unicode scalars and plain integer `Capo` tokens in the canonical range −1 through 24 into `music` when budget permits. Preserve −1 literally without inferring a transposition. The files include 133 occurrences of −2; warn and omit these, never clamp. Check raw spelling before numeric conversion. Omit an empty music object. Unsupported metadata alone cannot select an order or invalidate otherwise safe lyrics.

Count only fields actually left unmapped. Keep bounded examples for style, duration, unsupported tags and musical values. In `SongLibrary.svelte` and both locales separate field counts from skipped songs and playback blockers, showing a readable reason and location for the affected song. Use existing paged inspection where possible. If additional diagnostics are needed, update Rust DTOs, regenerate bindings and keep IPC in `src/services/desktop.ts`. Avoid raw song bodies in logs or aggregate reports.

## Risks / Trade-offs

- [False confidence in inferred markers] → Compare synthetic traces and authorized local playback where available. Record unsupported patterns separately. Never use a target acceptance percentage to force guesses.
- [More songs held, especially in bilingual books] → Explain ambiguous markers, retain all safe definitions and offer existing personal-copy recovery. Defer grouping until separate evidence establishes its semantics.
- [Previously imported songs may still play in the wrong order] → Document the no-overwrite behavior at reimport. Use an isolated empty test library for comparisons; never delete the operator's database.

## Migration Plan

Apply the mapping only during new imports. No database rewrite or automatic replay is needed. Verify on fresh and populated temporary databases. Rollback restores the previous importer for subsequent files; canonical records and preserved review fragments remain readable. Suspend affected imports if reverting to a version that ignores `Sequence`.
