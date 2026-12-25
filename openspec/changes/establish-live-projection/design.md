# Design

## Context

This is the first desktop prototype. The [live projection spec](specs/live-projection/spec.md) defines the behaviors to verify before connecting a library backend. The selected desktop stack is Electron with a web UI. The test data can be two fictional songs prepared entirely within the prototype.

## Goals / Non-Goals

- **Goals:** Verify display placement and recovery on physical hardware and keep the live control path local and deterministic.
- **Non-Goals:** Define a backend or persistence layer, introduce a networking protocol, or build a production installer. Durability across a full application exit is outside this prototype.

## Decisions

1. **Use two Electron windows and local IPC.** Keep the operator and audience views separate, with display enumeration and window placement in the main process. Send explicit operator commands over a narrow IPC interface. REST and WebSocket would add a service dependency to a hardware test that needs no network peers.
2. **Keep one in-memory live session independent of both windows.** The main process owns the prepared deck, live slide, and blackout state; the operator preview can remain in the operator view. An audience window receives the current snapshot when it opens, so recreating a window does not reset or advance the session. A shared database would add no value to this short-lived prototype.
3. **Start with a frameless audience window sized to the selected display bounds.** Use Electron's display coordinates and handle display addition, removal, and metrics changes. Compare native fullscreen if the frameless approach cannot hide system UI or reliably preserve operator focus; verify macOS Spaces behavior before choosing. Do not treat display reconnection as permission to resume.
4. **Test outages without adding production dependencies.** Prepare the deck locally and test manual control with networking disabled. If a simulated auxiliary service is used to exercise a stop or timeout while projecting, keep it outside the command path; do not introduce NestJS, PostgreSQL, or an AI runtime just for the prototype.

## Risks / Trade-offs

- **Hotplug can cause the OS to reposition windows** → Check the physical output during disconnect and reconnect, including transient exposure on the operator screen. Hide or close output and require explicit resume. Treat unwanted fallback as a failed hardware check.
- **Mixed display scaling and fullscreen behavior differ by platform** → Start on Apple Silicon macOS with a physical projector, then repeat on Windows. Cover mixed DPI, different resolutions and aspect ratios, an external display positioned left of the primary display, and mirrored mode.
- **Keeping the deck in memory means full process termination loses the session** → Limit the prototype's recovery claim to display loss and auxiliary service outages. Evaluate persistence separately.
