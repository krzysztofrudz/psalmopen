# Proposal

## Why

The native Tauri workspace uses the same fixed-size `SlideCanvas` for every display and can clip text even at its current minimum font size. Operators need the full slide and a preview that accurately shows the selected output's layout.

## What Changes

- Preserve the standard font when up to 11 visual lines fit; otherwise use the largest fitting smaller size with the agreed line-height multiplier of 1.25.
- Fit the unmodified text of one slide to its output, including wrapped and blank lines, without adding, cutting or scrolling slides.
- Remove the native editor and queue's automatic 16-line/360-character subdivision. Keep stored song parts and author-selected boundaries.
- Give physical routes independent layouts based on their actual canvas geometry. Keep the 1920 × 1080 reference canvas for Virtual Audience Display and offline preview.
- Let operators inspect the layout for each relevant output without changing routing, preview selection, or live state.

## Capabilities

### New Capabilities

- `projection-text-layout`: adaptive slide typography and output-specific operator previews.

### Modified Capabilities

None. The change builds on native routing and the independent virtual audience established by the active Tauri workspace and presentation changes.

## Impact

Tauri presentation input, display snapshots and generated TypeScript bindings, Svelte `SlideCanvas`, physical output and workspace monitor views. No new dependencies or changes to storage or the Electron prototype.
