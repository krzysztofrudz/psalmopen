# Proposal

## Why

The current operator view uses a fixed grid with a binary enlarge mode. It is hard to adapt to a smaller window, and the flat slide queue hides the boundary between preparing content and sending it to the audience.

## What Changes

- Add a locally remembered Light, Dark or System appearance for the operator toolbar and workspace, preserving the existing dark palette and fixed projection colors.

- Replace binary enlargement with continuous workspace and individual panel zoom. Keep panels in an adaptive layout, with rearranging, resizing, adding, removing, and local layout restore.
- Build a meeting queue of songs, manual text, and Scripture excerpts. Reorder entries by drag and drop; choose and repeat individual verses and choruses.
- Distinguish the queued, previewed, and live items. Provide explicit Play, Stop, and Blackout, with visible feedback about the audience output.
- Reuse local title and lyrics search and the existing lyrics editor. Let an operator enter a Scripture excerpt and reference without requiring a downloaded Bible.
- Unify library and spontaneous text preparation in one multiline editor. Preview complete text and individual slides before independently saving, queueing or publishing. Allow removal even during playback.

## Capabilities

### New Capabilities

- `worship-workspace`: An adaptive operator workspace whose layout, scale, and panel visibility are independent of projection.
- `worship-meeting-queue`: Ordered meeting entries, configurable song parts, and manual playback to the selected audience output.

### Modified Capabilities

## Impact

- Builds on the active `establish-tauri-presentation-engine` and `establish-offline-song-library` changes. Existing library and presentation requirements still apply; implement the new queue on top of them.
- Uses ArtCraft Launcher as an interaction reference for continuous zoom, not as a windowing model. Operator panels do not float or detach.
- Bring the approved monitor map, identification, and live/preview routing into Tauri and Rust. Reuse the recovery requirements of `establish-live-projection`. Keep real projector and cable tests separate.
- No downloaded Scripture catalog, media playback, automatic advancement, or persistent meeting queue is required. Layout persistence is local to the operator.
