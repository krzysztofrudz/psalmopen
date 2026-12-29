# Tasks

## 1. Rust presentation session

- [x] 1.1 Start from an implementation base containing the archived Tauri foundation. Add the bundled sample deck and a Rust-owned in-memory session with a first live slide, blackout off, and stopped output.
- [x] 1.2 Implement explicit publish, bounded previous/next, desired blackout state, and revision increments. Unit-test invalid slide IDs, deck boundaries, no-op revisions, and publishing/navigating during blackout.

## 2. IPC and virtual window

- [x] 2.1 Export the Rust IPC actions and snapshots with Serde/ts-rs; add typed frontend calls and targeted events. Run `pnpm bindings:generate`; verify wire serialization and `pnpm bindings:check`.
- [x] 2.2 Add the local audience capability and reuse the bundled entry point and navigation guard. Verify local operator access, read-only audience access, denied audience mutation/operator-state access, and denial for other labels and remote origins.
- [x] 2.3 Implement explicit single-window Start/Stop, readiness before reveal, and close/reopen without resetting state. Handle failed creation/initialization and stale lifecycle callbacks; verify main-window close exits even with audience open.
- [ ] 2.4 Subscribe before fetching snapshots and apply only newer revisions. Verify older responses, duplicate updates, failed commands and resync, close during startup, and listener cleanup including late registration.

## 3. Operator and audience UI

- [x] 3.1 Build the operator layout with the slide list, independent preview, live monitor, output controls, and retained foundation diagnostics. Verify selecting a slide does not publish it; Previous/Next act on live without changing the preview.
- [x] 3.2 Use the same `SlideCanvas` in both views. Verify black letterboxing, uniform 1920 × 1080 fitting in wide and tall viewports, blackout across the whole audience content area, and no operator controls or simulation labels in that window.
- [x] 3.3 Add the shared handlers for buttons and window-local shortcuts, and typed PL/EN UI strings with an in-session switch. Verify editable/focused controls, key repeat, and audience focus do not trigger commands; switching language must preserve presentation state and slide text.

## 4. Acceptance and platform evidence

- [x] 4.1 Exercise the prototype's manual rehearsal cases on a packaged Tauri build: offline startup with one window, explicit virtual opening, preview/publish, navigation boundaries, resize, blackout, independent close, and reopen to the latest state both with and without blackout. Include a live change while the audience window is closed.
- [ ] 4.2 Run `pnpm verify`, `pnpm build`, and `openspec validate --all --strict`. Confirm native release compilation on macOS ARM64 and Intel, Windows x64, and Linux x64; record packaging, startup, native window/IPC and keyboard checks separately per platform, including Linux X11 and Wayland where available. Mark unavailable runtime checks unverified.
- [x] 4.3 Update the English user instructions for controls, shortcuts, PL/EN, and session lifetime. Record what was tested versus deferred, and confirm the Electron prototype and projector/recognition behavior were not changed.
