# Design

## Context

`OperatorView.svelte` has a three-column grid with a binary `enlarged` state. Its gesture handling was exercised with synthetic events, which did not prove delivery from a physical Mac trackpad. `SlideCanvas.svelte` already scales the operator and audience previews proportionally. Rust currently owns a flat live deck; the offline SQLite library searches titles and lyrics and stores manually entered text. The virtual audience is a separate Tauri window. Physical display selection remains a separate active change.

The expanded native scope includes the prototype's screen map. Use local Tauri windows owned by Rust for each assigned monitor. Screen assignments expire on disconnect; moving an assignment releases its source only after destination setup. Keep the operator monitor available. No Python server, Swift helper, or browser process is required.

## Goals / Non-Goals

**Goals:** Continuous zoom on a real trackpad, adaptive panel layout, clear meeting controls, and isolated output. Preserve offline operation and PL/EN UI.

**Non-goals:** A free-floating desktop, detached operator windows, a copied ArtCraft theme, Bible catalog licensing/import, media playback, automatic advancement, or persistent meeting playlists.

## Decisions

### Operator appearance

Keep the mode in a separate local preference, defaulting to Dark for existing installations. Resolve System through the webview's live color scheme preference. Apply semantic CSS custom properties to the operator root only. Use soft gray surfaces, teal selections and amber live indicators in Light. Keep fixed slide and identification colors independent of both palettes. Changing mode updates styles in place without remounting tiles or calling presentation commands.

### Single editor and isolated playback

Keep the draft in the library tile. Search results open editable copies; the operator can return to the results or start a new text. Use one Rust slide splitter for preview, enqueue and direct publication. Derive a missing title from the first nonempty line. Save creates a personal-library record under the existing duplicate policy. Direct playback owns a temporary sequence outside the queue. Removing the active entry preserves its current slide until an explicit presentation command. Keep tile sizing, gestures, order and persistence unchanged.

### Adaptive operator layout

Keep a responsive layout of library, meeting queue, preview, and live monitor panels, with a compact persistent control strip and a panel chooser. Reorder panels by dragging their headers into layout positions or by keyboard. Resize by dragging a divider; closing hides an instance, and adding restores a supported panel without creating a native window. Save order, visibility, proportions, and zooms locally with a versioned schema. Recover missing or invalid preferences with defaults. Use flexible tracks, a scrollable body, and a narrow-layout stack instead of fixed pixel positions.

Use independent continuous workspace and panel scales. A dedicated workspace margin or toolbar receives workspace pinches; a pinch starting over a panel belongs to that panel for the gesture's duration. A divider changes proportions, while panel pinch changes its preferred size and content scale. Reflow as available space changes and bound scale to keep interactive controls reachable. Move positions are logical layout slots; the operator can choose order and proportions, not arbitrary floating coordinates.

First prove real gesture delivery in packaged macOS WKWebView. Handle the platform gesture when delivered; if required, evaluate the smallest native bridge before choosing a dependency. Coalesce UI updates per animation frame and persist settled values. Provide visible zoom controls and keyboard equivalents. Test on a real trackpad: a synthetic gesture is a regression test, not acceptance evidence by itself.

### Queue and launch controls

Keep content and live transport in Rust and layout in the operator UI. Replace the flat queue's identity with stable entry and part IDs, retaining a frozen frame across queue edits. Preserve duplicate chorus references in ordered sequences. Existing imports may lack reliable part names; provide stable part labels or indices rather than guessing structure from content. Use existing SQLite search and lyrics input, plus manual Scripture excerpt and reference fields. Never download a Bible or send user-entered content to another service.

Keep preview selection distinct from the current live frame. Play publishes the preview without auto-advancing. Stop clears the frame but preserves the session and preview. Blackout masks the current frame and is independent of Play/Stop; Play while blacked out can prepare a live frame underneath it. Preserve a blackout flag through Stop so turning it off alone does not restore content. Keep target connection, playback, and blackout separately visible. Confirm live delivery using a revision-matched acknowledgement from the current audience instance when reporting that a frame is visible; a command response alone is not confirmation.

```mermaid
flowchart LR
    L["Local library and manual text"] --> Q["Rust meeting queue"]
    Q --> P["Operator preview"]
    P -->|"Play"| R["Rust live transport"]
    R --> A["Independent audience output"]
    A -->|"Frame revision acknowledgement"| R
    S["Operator layout and zoom"] --> P
    S --> O["Other operator panels"]
```

## Risks / Trade-offs

- WebView gesture delivery differs by platform. Record the event path and actual trackpad behavior on macOS; record real results or unavailable evidence for other supported platforms.
- Workspace zoom, panel resize and responsive reflow can interfere. Give each gesture one owner, keep drag handles distinct from content, and test at narrow widths and mixed DPI.
- Reordering the currently live entry can otherwise change what the audience sees. Verify stable identities, no unsolicited output updates, and delayed or stale acknowledgements.
- Physical output acceptance depends on the separate routing change and actual hardware; virtual tests do not establish physical support.
