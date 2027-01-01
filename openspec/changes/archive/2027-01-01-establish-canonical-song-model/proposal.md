# Establish a canonical song model

## Why

The current library stores the expanded performance. A repeated chorus loses its identity and a verse omitted from the arrangement can disappear from search. Keeping definitions, arrangement and presentation occurrences separate allows a community to prepare several versions of a song while protecting what is on screen.

## What Changes

- Define a draft song document with a local JSON Schema and an offline Rust validation contract.
- Preserve all sections and credits. Resolve explicit arrangements into bounded, immutable playback snapshots. Keep personal copies independent.
- Specify migration from flat rows, safe behavior for oversized orders, exact Play targets, correct live markers and queue-independent direct Live.
- Preserve the existing one-click flow for every playable entry. Unresolved arrangements stay in preparation until a valid selection exists.

## Capabilities

### New Capabilities

- `canonical-song-model` covers the model, identity, validation, storage boundary and projection into existing operator actions.

### Modified Capabilities

None in the consolidated spec tree. This proposal supplies the model used by the active offline library and direct playback changes. Existing queue, publication, Stop, blackout and delivery rules continue to apply.

## Impact

Implementation spans Rust, SQLite and its search index, generated IPC definitions and Svelte row identity. The change does not replace linked songs, add an importer, publish a file format or change the research package.

This revision isolates incompatible records, bounds queue mutations and IPC responses, and orders competing Live actions across sources. Chord anchors and a separate variant selector are deferred.

Read [design.md](design.md) for the four review decisions, [the requirements](specs/canonical-song-model/spec.md) for acceptance, [the contract](contract/README.md) for examples and [tasks.md](tasks.md) for implementation progress.
