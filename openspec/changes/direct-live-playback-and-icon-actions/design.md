# Design

## Context

The [proposal](proposal.md) covers the operator problem. The [playback](specs/direct-live-playback/spec.md) and [icon](specs/operator-icon-actions/spec.md) deltas define observable behavior. Relevant baselines on `develop`:

| Area | Current behavior and constraint |
|---|---|
| [Meeting queue](../redesign-worship-workspace/specs/worship-meeting-queue/spec.md) | “Control presentation explicitly” describes Play as publishing Preview. Keep that contract for Preview, footer and Enter. A row has its own explicit target. The current README's queue-only footer rule must expand to stored previews. |
| [Library](../establish-offline-song-library/specs/offline-song-library/spec.md) | Appending preserves preview and live. `SongLibrary.svelte` currently opens the editor on a title. `StoredSong::editor_text` joins imported parts with blank lines, so passing editor text to `Draft` can merge slides. |
| [Presentation](../establish-tauri-presentation-engine/specs/presentation-engine/spec.md) | `Session` owns deck, detached playback, cursor, blackout, playing and revisions. `OperatorView` keeps a numeric queue selection. `ScreenMap` pushes that ID to `Routing::Preview`; `displays.rs` indexes the deck. |
| [Workspace](../redesign-worship-workspace/specs/worship-workspace/spec.md) | `MeetingQueue.svelte` renders the actual nested slide list. `SlideList.svelte` currently has no caller. `Workspace.svelte` provides reveal, layout persistence and a tooltip limited to headers and resize handles. |
| [Text layout](../adaptive-projection-font-size/specs/projection-text-layout/spec.md) | `ProjectionMonitor` selects inspection geometry independently of routing. Keep `SlideCanvas`, authored boundaries, per-target fitting and output colors intact. |

These are active changes. Keep their artifacts and `desktop-runtime` intact. During consolidation, read “Play” in the queue's preview scenario as the contextual Preview action; the new requirements add targeted actions. No prior verification result establishes the new behavior.

## Goals / Non-Goals

**Goals:** One Rust live transition for every publication, a single working preview shared with assigned preview displays, stable identities across reads and edits, and one input contract for the new controls.

**Non-Goals:** No new panel, persistent session, playback history, auto-advance, queue text editor, destructive library operation, new shortcut for going live, German locale, icon font, third-party library or general toolbar redesign. The editor's local draft preview stays independent.

## Decisions

### 1. Resolve the clicked target explicitly

Use the following table for pointer and keyboard activation. “First” means first in current playback order. UI positions start at 1; Rust indices start at 0. A title includes its metadata or slide excerpt. It has its own button and never wraps other buttons. There is no row-wide or double-click action.

| Surface | Title or Eye | Play | Other actions |
|---|---|---|---|
| Search result | Read song by string ID, preview part 1, show its slide list below the Preview canvas | Start this stored song at part 1 | Plus appends its stored parts; Pencil opens its editable copy |
| Stored slide in Preview | Select that song ID and occurrence | Start that song at that occurrence | None |
| Queue entry | Keep its selected occurrence, else first included, else first skipped; expand its parts | First included, even if a different part is selected; disable if none | Grip and arrows move the group; Trash removes it by entry ID |
| Expanded queue slide | Select its stable slide ID even if skipped | Publish this ID only; disable if skipped | Grip and arrows within group; Repeat, Skip or Include |
| Latest successful append notice | Eye selects the first appended slide by ID, even if since skipped | None | Replace notice on next successful append; clear when that entry disappears |
| Preview, footer, eligible Enter | — | Publish exact committed preview if ready and eligible | Hide/show never changes the target |
| Editor | Local picker and arrows inspect the draft only | Existing `Draft` action at the chosen index | Plus queues the whole draft; Save writes a personal copy with existing duplicate handling |

Entry Play always starts the entry so a hidden preview cannot change its meaning. Title and Eye share one handler. A direct Play leaves the next cue ready; staging the row through the preview first would overwrite that cue and could expose it on a second screen. Play is never a pause, toggle, advance or unmask operation.

In `OperatorView.svelte`, replace `selected` as the sole preview key. Render a library selection with the existing `SlideList.svelte` adapted for stored occurrences, and keep queued slides in `MeetingQueue`. Only the entry owning the queue preview expands. Selecting a library preview collapses the queue details; scrolling, filtering, Play and layout changes do not discard the preview. Keep the selected Preview canvas, target selector and publish control above the stored list. Show the song title and part number, plus a short first-line excerpt per slide; preserve the full text in the canvas. A hidden panel remains mounted. Call `showPanel("preview")` only after a successful title/Eye selection, including reselection, retaining order, widths, scales and unrelated visibility. Preserve existing focus-on-restore behavior; if a selection removes its own trigger, focus the Preview heading.

Keep `SongLibrary.open` for Pencil and New text only. Returning to a parked draft keeps its picker, dirty flag and settings. Cancel pending replacement on Cancel or returning to the draft; invalidate earlier reads on a later edit request or teardown. On confirmed replacement retain the previous draft until a successful read. Focus the editable body on open. The existing inline discard choice is the only confirmation. Search, pagination, import, editor modes, save, rehearsal loading, display and panel controls retain their existing purpose. Remove decorative `+` prefixes from New text and Repeat in the changed surfaces to keep Plus unambiguous.

### 2. Use the existing Rust sequences and one publication path

- In `src-tauri/src/presentation.rs`, extract the stored-part construction from `Session::enqueue` into one pure builder for enqueue, stored preview and direct playback. Take `StoredSong.title` and `verses` in stored order, drop whitespace-only parts, keep every other string verbatim, including interior blank lines and literal separator text. Preserve repetitions. Reject zero or more than 5,000 usable parts. Apply the combined queue limit only on append. Allocate fresh session IDs for committed sequences only, checking bounds before mutation. Keep `draft`, `text_sections`, Scripture and personal editor serialization unchanged.
- In `contracts.rs`, extend `PresentationAction` with `library { songId, index }`. In `presentation_ipc.rs`, resolve the record with `library::read_song` asynchronously before the main-thread session mutation. The library is append-only; the same ID resolves to the same stored sequence. Revalidate the index. Use the same detached sequence installation as `Draft`, with the source attached. Never enqueue and remove a temporary item. Reuse existing `Publish { slideId }` for both queue controls: compute the entry's first included ID once in the existing group projection, capture it on activation, and let Rust validate ID and inclusion. Serialize edits with publication so the target cannot move during resolution.
- Factor a single commit step for accepted `Session` transitions. Validate and construct candidates before replacing anything. Preserve `blackout`; set `playing=true` for publication. Update live state, clear confirmation, increment frame and operator revisions and call existing `publish` exactly once per changed frame. Keep the existing audience snapshot shape, instance checks and physical polling. A current, already playing queue ID or stored song ID/index is a no-op; for an identical draft compare the prepared sequence and index ignoring allocated IDs. A different source with identical text is a real change. From Stop, the same target resumes. Moving from one part to another in the same detached sequence reuses it.
- Represent live origin in Rust alongside playback: queue (existing slide/entry IDs), library (song ID and current index), draft (current index), or removed (frozen slide). Derive the index from the active sequence and cursor on navigation. Export the tagged origin and decimal `frameRevision` on `OperatorSnapshot` only. Queue moves update display ordinals from the deck; never match by title, excerpt, index alone or draft preview IDs. Removing the active entry freezes one slide and changes origin to removed, without emitting a new audience frame. No navigation from that single frame. A new accepted publication replaces the prior source.

### 3. Share preview selection with physical preview routes

Use one Rust preview selection in the session because both the operator and native routes consume it. Extend the existing main-only `Routing::Preview` payload to accept a tagged queue slide ID or library song ID/index. Return the committed preview from `route` for this variant and `null` for other variants. Include the same preview state in `OperatorBootstrap` for first load and recovery. Remove the numeric `Layout.preview` and the `ScreenMap` effect that republishes `selected`; invoke preview selection from the explicit operator handler through `src/services/desktop.ts`. Keep assignments and screen discovery in `ScreenMap`.

| State | Representation and transition |
|---|---|
| Empty | No selection, blank monitor, localized empty message, preview publication disabled. Start a fresh demo session on its first queue ID as today. After removal clear the selected ID atomically; delete the automatic `deck[0]` fallback in `update`. Appends never select. |
| Queue | Resolve the ID against the current deck. A skip changes eligibility immediately. Reorder and repeat keep the ID. Other edits retain it while it exists. |
| Library | Hold one read-only prepared sequence, song ID and index in the session. Return that sequence for the list; its local slide numbers are scoped to this source. Select another index from the held sequence. Retain across searches, edits and queue mutations. |
| Loading | Retain the last committed preview on its displays, flag loading in the operator UI and disable only preview publication for this reason. On failure retain the last valid selection and show a localized inline error. No implicit retry. |

Use a preview request counter reserved in Rust before any async song read. Commit only the newest request; invalidate outstanding reads on a newer selection. Mirror with a local request token for reveal, errors and teardown. Use an independent monotonic decimal preview revision on committed changes and bootstrap; ignore older preview payloads, including those from an overlapping append. Clearing the selected queue item invalidates its pending selection; revalidate queue IDs at commit. A preview change never increments the **live** frame revision. Keep long song reads outside session and display locks.

`output_frame` reads the committed preview slide using the preview revision for `Role::Preview`. For empty preview, return an explicit black snapshot with a blank slide and fresh token. Returning `None` means “keep showing the previous frame” in `Projection.svelte`. Preserve `Output::frame` token matching with canvas geometry, invalidate old preview acknowledgements on a change and scope acknowledgement to that role. Never place preview data on the virtual audience channel. Keep the existing lock order; release session guards before interacting with windows or emitting events.

### 4. Keep status accurate during changes

Apply the following rules in order. The footer remains visible with localized source, title, occurrence, mask and named target states even when the Live tile is hidden. Use entry and part ordinals for queue items, song and part for library, and explicit Draft or Removed labels for detached material. If the screen list cannot refresh, show unknown delivery for physical outputs until a successful refresh. Never infer visibility from an IPC response.

| Condition | Operator feedback |
|---|---|
| `!playing` | Stopped, no current markers; retain any blackout indication and connection statuses. |
| Playing and masked | Mark source as current under blackout. Both live surfaces are black. Report target receipts as masked, never as visible content. |
| Playing with no live route | Current locally; No output or Unavailable as applicable. A preview-only route never counts. |
| At least one live target, zero current receipts | Current, Waiting; distinguish opening virtual output. |
| Some current receipts | Current, Partial; list each receiving and waiting target separately. |
| All current live targets acknowledged | Live; identify the source row and exact visible occurrence. |

Always derive row markers from the accepted snapshot, with `playing` as a gate. Use a localized Preview label and selected outline on the title (`aria-pressed`), a separate leading bar and localized Current/Live text for playback, and `aria-current="true"` on the current item within each relevant list. Both cues can coexist. Include the current occurrence on collapsed groups. Keep delivery details in the existing footer status region, announce changes only, and render error messages in an inline alert. Source markers are current even while waiting; only full unmasked receipt earns the Live label.

For virtual delivery use `output === active` and `confirmed` on the same operator snapshot. For physical routes extend `Screen` with the nullable acknowledged revision for that route. Require role `live`, current assignment, `confirmed` and equality with `frameRevision`. Existing boolean-only polling can briefly reuse the previous slide's confirmation. Invalidate outdated screen reads on reassignment, detach or a newer refresh; clear retired confirmations immediately. Geometry changes retain the existing token invalidation. Retain `isNewer` and numeric comparison of decimal revisions. Keep deck responses ordered separately from snapshot events: a newer acknowledgement can arrive before an append response carrying the only updated deck.

### 5. Bound asynchronous actions and recover safely

Use the existing `run` gate for queue and transport mutations. Capture stable targets synchronously; reject re-entry immediately in handlers as well as disabling affected buttons. There is no deferred click queue. Release the gate on command completion without waiting for audience acknowledgement. Search and preview reads use their own tokens. During a search refresh, disable actions on stale result rows until results settle. While a draft is invalid, saving or awaiting fresh `previewText`, disable draft Plus and Play. Disable movement at boundaries, Repeat and Plus at the queue limit, Play for omitted slides or all-skipped groups, and publication until bootstrap succeeds. Expose remaining queue capacity from Rust in the operator bootstrap for these guards; enforce limits again during commit. Never disable direct Play merely because Preview is hidden, the queue is full, an output is missing or blackout is active.

During the asynchronous library Play read, keep Stop and blackout controls available independently of the pending Play. Give Stop precedence even from stopped playback. In Rust, reserve a pending library request token before awaiting storage. Stop invalidates it even if no frame changes; discard a superseded result silently before commit. If publication committed first, Stop clears it normally. A mask change takes effect immediately without canceling the read; commit uses the latest mask. Serialize mask changes with each other, keeping Stop available. A late Play response cannot undo a newer Stop or blackout snapshot. Keep the existing shortcut focus rules.

On a rejected read keep committed state; on an uncertain mutation use `loadOperator` to recover deck, preview and snapshot before enabling another mutation. Keep the inline alert and a retry **read** if recovery fails. Avoid reloading the window, losing a draft or automatically replaying a command. Distinguish invalid source, missing/omitted part, full queue, read failure and uncertain delivery with local dictionary keys. Do not log lyrics. A delivery failure after commit keeps that current source and reports the failed output; reconnect explicitly. Cancel listeners, timers, pending tooltip work and stale UI callbacks on teardown. No extra backend subscription.

### 6. Share controls, names and hints

Create `src/presentation/IconButton.svelte` using Svelte 5 Runes and a native `button type="button"`. Inputs: typed icon name, localized action/target label, optional localized disabled reason, activation callback and optional Grip drag/key handlers. Derive Play and Trash styles from icon identity. Use local inline SVG geometry in one `24 × 24` view box, consistent 2-unit rounded strokes, filled right-facing Play triangle, six-dot Grip, `currentColor`, `aria-hidden="true"`, `focusable="false"` and pointer events on the button only. Reuse this component for all controls in the icon delta. No emoji, remote sprite, HTML injection or action dispatch inside the graphic.

- Use `aria-disabled` and explicit click, key and drag guards for unavailable icon buttons so focus hints remain accessible. Suppress repeated Enter/Space keydowns and let a single native click handle activation. Do not synthesize a second click on keydown. Extend `handleShortcut` guards for SVG descendants and consuming controls; keep editing, library, modifiers, IME, repeat and default-prevented exclusions. Grip uses Up/Down, with adjacent arrow buttons as the click alternative. Click, Enter or Space on Grip alone shows its movement hint and never moves. Pass the original item and kind through drag state; accept only local matching targets. Use `QueueEdit::Move` with representative first slide IDs for group moves (`whole=true`), exact occurrence IDs for slide moves (`whole=false`). Stop propagation at the handle/drop zone, clear on dragend, Escape, invalid drop or teardown, and suppress the drag-ending click. Keep keyed rows and focus the moved control after `tick`.
- Use `messages[language]` in `locale.ts` for action names, target descriptions, disabled reasons, status and feedback. Keep existing keys with the same meaning. Add paired EN/PL strings for missing meanings. Compose `action: target` plus the reason when unavailable. Target descriptions: title and book with number when present for a result; queue position and title for an entry; parent and current part number for a slide; Preview or Draft plus title and part for contextual Play. Use “Play from start” for a result, “Play first included slide” for an entry, “Play this slide” for a slide and “Publish preview” for Preview. Use distinct “Remove from queue” and “Drag or use Up/Down to reorder” labels. Never translate content. Test long translations using fixtures only.
- Extend the single delegated `Workspace` hint mechanism to recognize marked action buttons anywhere in the operator window, including the footer. Use `Element.closest`, track the anchor element, and derive the visible `role="tooltip"` text from its current accessible label. Keep the accessible name independent of the tooltip. Use one fixed overlay outside panel overflow, no `title` attribute, no focus transfer. Prefer focused control on focus, hovered control on pointer entry; restore the remaining trigger on exit. Ignore internal transitions. Escape or another dismissal suppresses reopening until fresh entry/focus. Clean up on hidden panel, removed anchor, captured nested scroll, resize or teardown. Measure after render and locale change, place above if it fits, otherwise below, clamp to an 8 px viewport inset; wrap anywhere, cap width at `min(320px, 100vw - 16px)` and allow vertical scrolling for exceptionally tall hints. Keep the hint hoverable until the pointer leaves both trigger and hint.

### 7. Fit the existing panels

Use a wrapping flex row, a flexible wrapping title (`min-width:0`, `overflow-wrap:anywhere`) and a wrapping action group with 4 px gaps. Give each action a nonshrinking square `clamp(32px, 2.25em, 48px)` and its glyph `clamp(18px, 1.25em, 26px)`. Give title buttons at least 32 px height and width. Keep action text out of layout. Place status text on a separate wrapping line, reserve outline space and wrap controls below the title when necessary. Use available panel width, independent of window breakpoints. Preserve scrollability at combined zoom extremes and keep the footer controls reachable.

Use `theme.css` semantic colors under `data-theme`. Neutral buttons use control and control-hover surfaces, Trash uses danger-hover, Play uses accent/on-accent with a distinct hover outline. Use an inset pressed edge, an offset 2 px focus ring and a muted disabled surface without active styling. Preserve the ring on disabled and programmatically restored focus. Use selected/accent for Preview and live for the current bar and text. Do not apply theme tokens to projection content. Keep `psalmopen.layout.v1`, persisted theme, pinch ownership, header dragging and resize behavior. A fixed grid sized for English labels would break narrow customized tiles.

## Risks / Trade-offs

- **Accidental publication** → Separate buttons, contextual names, no implicit preview write, guarded keyboard handling and grip-only dragging.
- **Song reads and concurrent events** → Keep one stored preview sequence in memory; use independent preview and live revisions. Test delayed reads and acknowledgements in both orders.
- **Missing physical evidence** → A receipt indicates the current WebView applied a frame. Verify actual monitors, routing, pointer input and trackpad gestures separately.
- **Control density** → Allow vertical reflow. Preserve visible actions, focus and minimum hit areas instead of hiding them in a menu.

## Migration Plan

Ship Rust contracts, regenerated TypeScript, typed desktop service and views together. Use existing main-only commands and permissions. No database or preference migration. Update the English operator guide for title versus Pencil, row Play versus preview publication and delivery states. Roll back by restoring the previous complete application bundle; session state already resets on restart.
