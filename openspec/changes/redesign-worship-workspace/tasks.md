# Tasks

## 1. Workspace interaction

- [ ] 1.1 Verify the physical Mac trackpad event path in a packaged build. Implement separate workspace and panel scales, anchored continuous pinch, zoom controls and reset. Verify visible intermediate sizes, no snap on release, and no operator commands from gestures.
- [ ] 1.2 Implement responsive panel placement, divider resizing, add/hide/reopen controls, accessible move controls, and local layout persistence. Verify reflow at 800 × 600 logical pixels, wider layouts, a display change, and restart/reset.
- [x] 1.3 Reuse the shared slide renderer. While presenting, change the layout and both zoom levels; verify the audience frame, blackout state and output dimensions do not change.

## 2. Meeting queue and presentation

- [x] 2.1 Model ordered entries and part references in Rust; reuse local search and manual song editing and add manual Scripture text/reference. Verify mixed entries, stable IDs, and repeated or omitted parts.
- [x] 2.2 Implement drag-and-drop and keyboard-accessible reordering for entries and song parts. Verify order and retained preview/live selection during edits.
- [x] 2.3 Implement and label Play, Stop, Blackout, and output status. Test with active, stopped, blacked-out, and unavailable output, including outdated acknowledgements. Regenerate and verify IPC bindings.

## 3. Acceptance

- [ ] 3.1 Run a packaged offline rehearsal from search through live output. Verify the complete path with a physical trackpad on macOS and with mouse/keyboard alternatives. Record actual platform coverage and distinguish virtual from physical projection.
- [x] 3.2 Run `pnpm verify`, `pnpm build`, and `openspec validate --all --strict`. Update the English operator instructions and verification record, including gesture limitations and the dependency on physical-output routing.

## 4. Native display map

- [ ] 4.1 Identify monitors and assign, move or detach preview and live outputs from the Tauri operator. Verify on independent physical displays, including removal and explicit recovery.

## 5. Spontaneous worship

- [x] 5.1 Consolidate input and library selection in a single editor. Verify accent-insensitive search, whole-text and slide previews and independent save, queue and direct playback for untitled text.
- [x] 5.2 Verify drag and removal through an empty queue, preserving active playback and tile controls.

## 6. Operator appearance

- [x] 6.1 Implement and verify the localized, persistent Light, Dark and System toolbar control, semantic CSS colors, readable state contrast and unchanged layout and projection during switching.
