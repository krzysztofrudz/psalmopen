# Proposal

## Why

An operator following an unplanned change in worship should be able to put a song or a specific slide on air in one action while keeping the next cue ready. Today a library title opens the editor, queue playback requires a preview, and translated action labels compete with titles for space.

## What Changes

- Make a title and Eye open the same working Preview. Let the operator inspect and publish a stored song part without adding it to the queue. Move opening an editable copy to Pencil.
- Give each library result, queue entry and slide its own Play. Start a song at its first stored part, an entry at its first included part and a slide at that exact occurrence. Keep the working preview independent.
- Keep Plus, editing, reordering and removal safe during playback. Preserve the existing Preview, footer, keyboard and draft publication paths, Stop, blackout and explicit display assignment.
- Identify the current source and occurrence independently of preview selection. Distinguish confirmed delivery from waiting, partial delivery, masked playback, stopped playback and absent output.
- Use a shared, accessible SVG `IconButton` with Polish and English hints, stable target sizes and keyboard alternatives. Keep controls usable in both palettes, customized panels and future locales with longer labels.

## Capabilities

### New Capabilities

- `direct-live-playback`: Target resolution, shared preview, publication, preparation safety and truthful output feedback across content sources.
- `operator-icon-actions`: Contextual actions, input behavior, accessible names, tooltips and responsive presentation of operator controls.

### Modified Capabilities

None. `desktop-runtime` is the only consolidated capability. The new requirements extend the active presentation, library and workspace changes without editing their pending deltas. The design describes how direct Play coexists with their preview publication rules.

## Impact

- Rust session, SQLite song reads, presentation IPC, physical preview routing and generated operator contracts; Svelte operator views, localized messages, theme styles and tests.
- Reuse existing rendering, delivery, permissions and offline assets. No dependency, storage migration, new window, network service or additional language.
- Update operator guidance and collect separate software, packaged desktop and physical display evidence during implementation. This proposal contains planning artifacts only.
