# Design

## Context

`desktop-runtime` already provides the Tauri shell, restrictive local IPC, generated TypeScript contracts, and a four-target compile matrix. The Electron reference is under `prototypes/electron/`:

- `src/main.ts` owns the live slide and blackout. Previous/Next act on the live slide and clamp at the deck ends. Closing virtual output does not reset them.
- `ui/operator.js` keeps the preview selection local; incoming live updates do not overwrite it. `ui/audience.js` subscribes before requesting initial state and fits a 1920 × 1080 stage.
- `tests/audience-display.electron.cjs` exercises explicit startup, independent close/reopen, wide and tall viewports, preview isolation, publication, and blackout. The caption and physical-display cases remain references for later migrations. Shortcut mappings and PL/EN UI are additions in this change.
- `establish-live-projection` and `establish-virtual-audience-display` still describe the broader Electron behavior. This proposal implements their overlapping manual rehearsal behavior for Tauri, without closing their physical-display or recognition work.

## Goals / Non-Goals

**Goals:** One offline sample session, a usable operator workspace, a separate virtual audience, and deterministic synchronization across window startup, update, and teardown. No additional application dependency.

**Non-goals:** A projector target selector, fullscreen physical output, monitor topology or reconnection handling, audio/recognition, captions, persistent settings or sessions, database, import, and deck editing.

## Decisions

### Rust owns the live session

Use one small managed session. Embed a nonempty sample deck as a local Rust asset; keep its identifiers and text immutable for the session. Display slide numbers from one in the UI and validate a stable slide identifier for Publish in Rust. Keep the current live slide, blackout, virtual output lifecycle, and monotonic revision in Rust. The preview selection and UI language are local operator state; live changes never overwrite either. Initialize the preview to the live slide on first load, as in Electron.

Apply actions serially in Rust. Publish changes the live slide to the chosen preview; Previous/Next navigate live without wrapping; blackout masks rendering without changing the slide. Pass the desired blackout state to Rust instead of a toggle command. Navigation and publication remain possible while stopped or blacked out. Invalid requests leave state unchanged; writes with no visible effect do not increment the revision. Keep synchronizing state transitions separate from native window calls; never hold a state lock while creating windows or doing IPC.

### Typed snapshots and local authorization

Keep Tauri calls behind `src/services/desktop.ts`. Use generated Serde/ts-rs contracts for the operator bootstrap (deck and current state), operator snapshots, audience snapshots (current live slide and blackout only), and actions. The deck is sent to the operator at bootstrap. Give both views the same Rust-assigned revision as a decimal string to preserve `u64` precision; compare numerically in TypeScript. Send separate targeted events: an audience snapshot and an operator invalidation signal. Tauri event subscriptions can specify a target, so the operator signal carries no private data; the operator reads its snapshot through an ACL-protected command instead.

Register the listener before requesting a snapshot. Apply a snapshot, event, or command response only if its revision is newer than the last applied one. Payloads contain sufficient state to apply a newer revision even if an intermediate update was missed. On bootstrap/reconnect failure, show a retry or keep the audience black until initialized. On a failed command response, read the current snapshot before offering another action; do not automatically replay a potentially committed Next/Previous. If sending an audience update fails, treat output as unavailable, close or hide it where possible, and let the operator reopen it explicitly. An emission result by itself is not evidence that the WebView rendered the frame.

Keep the existing exact local `main` capability and add a separate exact local audience capability. The audience can read its output snapshot, listen/unlisten, and report readiness; it cannot fetch operator state or mutate anything. Keep the production CSP and same-origin local navigation policy. Select the root view using the actual Tauri window label; use the same bundled entry point for both windows. UI routing is not an authorization check.

```mermaid
flowchart LR
    P["Operator: private preview"] --> O["Operator: explicit live actions"]
    O -->|"Typed commands"| R["Rust: deck, live state, output lifecycle, revision"]
    R -->|"Protected snapshot / targeted change signal"| O
    R -->|"Audience snapshot / targeted updates"| A["Audience: read-only output"]
    A -->|"Read snapshot / report ready"| R
    P --> C["Shared SlideCanvas"]
    O --> C
    A --> C
```

### Window lifecycle and recovery

Start with `main` only. Create the audience on explicit Start, initially hidden with a black background. The audience subscribes, requests the current snapshot, applies it, then reports its applied revision. Rust only reveals the current window after checking that readiness has not been superseded by a close or a newer state. If the bootstrap revision is stale, refresh and report readiness again before revealing; do not wait for `requestAnimationFrame` in a hidden WebView. Track `stopped`, `opening`, and `active` at the native boundary. Tie callbacks to the current window instance so delayed ready/close events cannot affect a replacement. A second Start while opening or active must not create another window.

Stopping output or closing the audience window stops only the output. Reopen from the latest Rust snapshot, including changes made while closed. Closing `main` exits the process and closes the audience. No auto-reopen, automatic monitor placement, always-on-top, or fullscreen behavior is required. Use an asynchronous native creation path supported by Tauri/WebView2; keep a single ordinary resizable window and let the OS place it.

```mermaid
sequenceDiagram
    participant O as Operator
    participant R as Rust session
    participant A as Audience window
    O->>R: Start virtual output
    R->>A: Create hidden with black background
    A->>A: Subscribe to output updates
    A->>R: Request snapshot
    R-->>A: Live slide, blackout, revision
    A->>R: Ready at applied revision
    R-->>A: Reveal after current readiness check
    A->>R: Window closed
    R-->>O: Output stopped; live state retained
```

### Operator layout and Svelte components

```text
┌ PsalmOpen · Virtual output status ───── PL / EN ── Start / Stop ┐
│ Slide list          │ Preview             │ Live monitor      │
│ 01  …               │ Shared canvas       │ Shared canvas     │
│ 02  …               │ Publish preview →   │ Live / blackout   │
│ 03  …               │                     │                   │
├ Shortcut help ─────────────────── Previous · Next · Blackout ┤
└ Diagnostics (existing application info and IPC indicators) ──┘
```

- `OperatorView` owns local Runes state (selection, locale, availability) and connects IPC to `SlideList`, two `SlideCanvas` instances, and `PresentationControls`. On a narrow window, stack the panels and keep the live-control group visible without hiding status or focused elements. Distinguish preview and live by text, not color alone.
- `AudienceView` contains only the shared `SlideCanvas`; it subscribes to output state and releases its listener on teardown, including registration that resolves late. Reuse the foundation's handled unlisten pattern for both windows.
- `SlideCanvas` is presentation-only: props for slide and blackout, no IPC. Fit a fixed 1920 × 1080 stage inside its container with `min(width / 1920, height / 1080)`, CSS-pixel measurements and a `ResizeObserver` or equivalent. Keep both padding and blackout black, hide all slide text on blackout, and render plain text rather than HTML. Use bundled/system fonts and retain line breaks; the sample fixtures must fit on stage.
- Use local typed PL/EN string dictionaries, including diagnostics labels, accessible names, help and visible errors. Default to Polish for a Polish system locale, otherwise English; allow an immediate in-session switch. Keep deck text unchanged. Set the operator document language accordingly.
- Route buttons and shortcuts through the same handlers. Left/Right move live, Enter publishes only outside controls with native Enter activation, and B changes blackout. Ignore repeats, modifier combinations, composition, editable fields, and keys already consumed by a control. No global-shortcut plugin.

## Risks / Trade-offs

- **Reordered IPC and stale ready callbacks:** test delayed registration, an event before bootstrap response, close while opening, reopening during blackout, and stale callbacks. Record output errors without claiming a render acknowledgement.
- **Native windows and focus differ:** check opening, sizing, close/reopen, keyboard behavior and app exit on WKWebView, WebView2 and WebKitGTK. Include X11 and Wayland where available; do not treat compilation or simulated windows as runtime or projector evidence.
- **CSP and DPI:** verify the scaling method under production CSP on wide, tall, and high-DPI windows. Use CSS pixels to avoid double-scaling and check for wrapping or clipping with representative Polish text.
- **Scope overlap:** keep the existing Electron prototype and pending changes intact. Use the archived foundation as a prerequisite on the implementation base; don't infer that the migration PR has merged from the archive alone.
