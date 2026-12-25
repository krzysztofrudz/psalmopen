# Tasks

## 1. Prototype and live controls

- [x] 1.1 Set up the minimal Electron prototype with two fictional songs; verify a documented local launch opens the operator view without a running backend.
- [x] 1.2 Implement local session state, preview, publish, navigation, and blackout controls; verify that preview does not change the live slide and that restoring output after blackout shows the current live slide.
- [x] 1.3 Verify that a prepared session can still navigate, black out, and restore output with networking disabled. If using a simulated auxiliary service, stop it during projection and verify that the displayed slide and manual controls remain available.

## 2. External display and recovery

- [x] 2.1 Implement display selection and fullscreen placement; verify that audience output fills the selected external display without exposing the operator view, and that projection is unavailable without an independent display.
- [x] 2.2 Handle display removal and return; verify that output does not move to another display, that the operator sees a disconnect notice, and that explicit resume preserves the live slide and blackout state.

## 3. Physical hardware verification

The initial display-selection and disconnect checks used simulated display events in Electron.

Partial hardware result: On Apple M4 with macOS 26.6.2, a physical CX271 monitor
in extended desktop mode (2560 × 1440 at 60 Hz) held the frameless output at
its full display bounds while the operator window remained on the built-in
display. Preview isolation, publishing, offline navigation, and blackout and
restore passed. A physical cable disconnect and a projector run are pending.

- [ ] 3.1 Run the full projection contract on Apple Silicon macOS with a physical projector. Record the OS, connection type, fullscreen approach, and results for preview, blackout, offline control, and disconnect with explicit resume.
- [ ] 3.2 Repeat the contract on Windows and check platform-specific display cases on both systems: mixed scaling, non-default display placement, and mirrored mode. Record reproducible failures and repeat the affected scenarios after fixes before marking the contract verified.
