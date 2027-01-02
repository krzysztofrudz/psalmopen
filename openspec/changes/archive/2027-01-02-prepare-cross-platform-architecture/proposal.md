# Cross-platform architecture and portability

**Change:** `prepare-cross-platform-architecture` · **Target release:** 0.3.0

## Why

PsalmOpen can already prepare songs offline without a projector, but parts of that workflow still live beside native monitor, window and save-dialog code. Separating these responsibilities now makes the presentation engine, local library and Svelte frontend easier to reuse in future standalone iOS, iPadOS and Android applications while keeping the desktop experience stable.

## What Changes

- **A01:** Move Preview coordination to the Rust presentation layer. Order selections at authorized IPC admission so a delayed start cannot supersede a later choice. Retain `route` and all Preview targets.
- **A02:** Separate virtual audience creation, instance identity and timeout ownership from the in-memory presentation session. Preserve serialized transitions, publication order and delivery feedback.
- **A03:** Extract testable logical canvas calculations and per-route frame acknowledgements. Order overlapping Rust refreshes so older results cannot restore obsolete geometry or clear a newer receipt.
- **A04:** Separate desktop save dialogs from bounded original export and SQLite backup. Publish complete files without replacing a competing destination and clean up only owned work files. Preserve recovery databases with or without a search index.
- **A05:** Limit initialization edits to module wiring and command dispatch needed by these changes. Preserve desktop startup, CLI and shutdown.
- **A06:** Split frontend services by responsibility around one typed IPC transport. Migrate all callers and tests while retaining generated contracts, independent page streams and listener lifetimes. Reconcile the operator with the last committed Preview when a later choice fails during paging, without replaying either selection.
- **A07:** During implementation, update `AGENTS.md` and the README with dependency boundaries, offline ownership and the new IPC convention.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-runtime`: Specify continuity during virtual output failures, physical frame receipts across overlapping mode refreshes, and operator Preview recovery when local requests overlap.
- `canonical-song-model`: Specify Preview admission order independent of displays, destination ownership during saves and consistent recovery copies preserving the source index state.

The [design](design.md) distinguishes behavior to preserve from race fixes in Preview admission and recovery, display refresh ordering and destination ownership. The deltas leave pending requirements in other changes intact.

## Impact

- Affects Rust presentation, output integration and library export, TypeScript services and their consumers, regression tests and contributor guidance. No new UI, public command, event, permission, dependency, storage format or migration is planned.
- Saves require private working storage on the destination filesystem and atomic publication without replacement. If unavailable, the operation reports an error and leaves the selected path untouched.
- Use local desktop software checks, synthetic fixtures and simulated output transitions. Windows, Linux, physical devices, projectors and mobile toolchains are outside acceptance. Existing CI policy and independent verification work remain in place.
- Excludes mobile implementation and CI, desktop redesign, new user features, persistent meetings or sessions, synchronization, song model changes, release publication and version updates. The target release is planning metadata only.
