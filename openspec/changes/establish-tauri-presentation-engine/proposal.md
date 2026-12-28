# Proposal

## Why

The Tauri foundation verifies offline startup and IPC but cannot present a deck. Port the Electron prototype's manual rehearsal workflow first, so operators can exercise presentation controls on one screen before physical projection or library integration is migrated.

## What Changes

- Add a Rust-owned presentation session for a bundled sample deck held in memory. Keep the operator's preview independent of the current live slide; support explicit publish, bounded previous/next navigation, and blackout.
- Add one explicitly opened, resizable Virtual Audience Display. Reopening it restores the latest live slide and blackout for the same running session.
- Use a shared 1920 × 1080 renderer with proportional scaling and versioned, typed local IPC between the Rust backend and both windows.
- Add an operator layout with the slide list, preview, live monitor, output controls, focused keyboard shortcuts, and Polish/English UI.
- Keep the existing desktop diagnostics accessible. Preserve the supported desktop targets and verify runtime behavior separately from compilation.

## Capabilities

### New Capabilities

- `presentation-engine`: Offline manual presentation and rehearsal with a sample deck, an independent preview, and a synchronized virtual audience.

### Modified Capabilities

- `desktop-runtime`: Retain one operator window at startup and extend local IPC authorization only to the separate, read-only audience window used during rehearsal.

## Impact

- Adds Rust presentation logic, native window lifecycle, typed IPC contracts, and Svelte operator/audience views. No new runtime dependency is planned.
- Uses the Electron prototype and its regression tests as behavioral references. The existing live projection and virtual audience changes remain separate; this change covers manual virtual output only.
- Out of scope: physical display selection, fullscreen projector output and reconnect behavior, recognition/captions, library storage, import/search, deck editing, and session recovery after application exit.
