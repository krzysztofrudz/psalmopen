# Proposal

## Why

Three local VideoPsalm JSON songbooks contain 859 explicit `Sequence` fields among 996 rows. PsalmOpen currently reports these fields as unmapped and offers source-order playback, so an operator can accept a song with missing, extra or misplaced refrains.

## What Changes

- Interpret the observed `Sequence`, verse `Tag` and `ID` combinations using a bounded, conservative mapping. Handle repeated references and refrains already present several times in the file.
- **BREAKING** for new imports: a previously ignored explicit `Sequence` can change playback order or require review. Keep ambiguous songs out of playback, preserve safe originals on confirmation and explain the reason before import.
- Preserve supported `Key` and `Capo` values and distinguish metadata warnings from playback blockers in the operator UI.
- Retain existing `VerseOrder`, `VerseSequence` and genuinely unordered imports. Keep existing library rows and personal copies unchanged; repeating an import cannot repair a previous import in place.
- Verify with synthetic regression cases and optional offline checks on the three local books. Keep source files and song content outside Git.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `canonical-song-model`: add VideoPsalm-specific requirements for resolving foreign orders, handling ambiguity, mapping musical metadata and reporting import decisions.

## Impact

Rust library importer, canonical adapter, staging, inspection and persistence tests; typed Tauri diagnostics and Svelte library messages; import documentation and verification notes. Reuse existing canonical sections, arrangements, music and `order_review`. No new dependencies, permissions, schema migration, source replacement, archive reader or media playback.
