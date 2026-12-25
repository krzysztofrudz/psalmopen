# Tasks

## 1. Target and window lifecycle

- [x] 1.1 Add the virtual target and simulation indicator to the existing selection flow. Verify that with one physical screen an explicit start opens a separate resizable window and closing it leaves the operator and session intact.
- [x] 1.2 Isolate physical topology checks from virtual output. Verify in Electron that virtual output survives simulated connection changes, and physical disconnect still requires an explicit resume without opening virtual output.

## 2. Shared audience viewport

- [x] 2.1 Render virtual output in a fitted 1920 × 1080 logical canvas using the common audience renderer. Verify wide and tall window sizes preserve aspect ratio and full content, with black padding and no simulation label.
- [x] 2.2 Verify the common live controls in the virtual window: preview isolation, explicit publish, blackout and restore, and opted-in recognition captions. Document the one-screen rehearsal flow in the README.

## 3. Integration verification

- [x] 3.1 Run the virtual-display and existing recognition regression checks and the application build. Record the results as software verification without completing either physical-projector task.

Verification: Both Electron regression suites and the TypeScript build passed.
The virtual window opened visibly on Apple Silicon macOS with one native
display. Physical display changes were simulated in the regression suite;
the separate physical-projector tasks remain open.
