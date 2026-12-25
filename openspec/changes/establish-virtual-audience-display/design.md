# Design

## Context

`src/main.ts` currently models the active audience window by its physical display ID. It already sends a common state for slides, blackout, and captions to `ui/audience.html`. The separate [physical projection change](../establish-live-projection/) still has hardware tasks open; its physical-only behavior remains the baseline for that output mode.

## Goals / Non-Goals

- **Goals:** Extend target selection and window presentation while retaining one live session and rendering path.
- **Non-Goals:** Creating a display at the OS level, showing simultaneous physical and virtual output, or changing recognition behavior.

## Decisions

1. **Model the virtual target explicitly.** Use a stable virtual identifier distinct from numeric physical display IDs. Include it in the operator selector even when the OS exposes no eligible external display. Keep one active audience window and route display topology checks only to physical output. This avoids disguising the virtual option as a physical display with fictitious coordinates.
2. **Share the window setup and audience renderer.** Branch only for target-specific window options, close semantics, and viewport layout. The virtual window uses native resize and close controls and starts at a size that fits the operator's work area. Physical output keeps its frameless fullscreen placement. Both subscribe to the same audience state, so blackout and caption behavior do not need a second implementation.
3. **Fit a 16:9 canvas inside the virtual window.** Treat 1920 × 1080 as the logical canvas, not the native window size. Center and uniformly scale the canvas within the available client area, keeping text, padding, and caption positions relative to it. Use black padding instead of enforcing a fixed window aspect ratio, so developers can test wide and tall window sizes.
4. **Keep simulation identity in the operator state.** Derive the panel indicator from the active target; the audience renderer receives viewport mode only to choose the layout. Closing the virtual window returns to idle without resetting shared session state. Physical display loss retains its explicit-resume behavior.

## Risks / Trade-offs

- **Changing audience CSS could alter physical framing** → Apply the fixed-aspect canvas to virtual output only and verify the physical viewport in the existing Electron regression setup.
- **A simulated display could be confused with hardware coverage** → Exercise the actual virtual window and simulated physical events in regression tests; leave the macOS and Windows physical-projector tasks open.
