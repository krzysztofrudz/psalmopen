# Tasks

Implementation and verification checklist. Use the [design](design.md), [playback delta](specs/direct-live-playback/spec.md) and [icon delta](specs/operator-icon-actions/spec.md) together. Mark a task complete only after verifying its outcome.

## 1. Rust content and playback

- [x] 1.1 Extract one stored-part builder from `Session::enqueue`. Add Rust tests comparing preview, enqueue and direct playback for imported and personal songs, repetitions, blank lines, separators, empty input and limits (T01, T02).
- [x] 1.2 Add the library action, detached source identity and shared commit path in `contracts.rs` and `presentation.rs`. Test every source transition, same-target no-op, invalid index, skipped target, Stop, mask and navigation boundaries with exact revision assertions (T02–T05).
- [x] 1.3 Retain stable queue identities through move, repeat, omit, include, removal and empty queue. Verify frozen removal, independent sources and preserved frame acknowledgements with Rust tests (T04, T06).
- [x] 1.4 Resolve library Play with `read_song` in `presentation_ipc.rs`, then use the existing main-thread mutation and publication path. Test missing records, one changed frame per accepted transition, no intermediate publish and unchanged audience serialization (T01, T03, T07).

## 2. Working preview and delivery contracts

- [x] 2.1 Model empty, queue and stored previews in Rust. Initialize the demo, preserve preview on append, clear a removed selection and expose preview revision and remaining capacity in bootstrap. Test ID collisions, stale reads and recovery (T06–T08).
- [x] 2.2 Extend `Routing::Preview`, `route`, `screens` and `output_frame` as in design sections 3–4. Verify stored and queue preview routing, an explicit black clear, independent frame tokens, geometry changes and stale receipts in `displays.rs` tests (T08, T09).
- [x] 2.3 Export live origin, frame revision, preview state, actions and physical receipt fields through the Rust contract tests. Run `pnpm bindings:generate`, review the generated diff, run `pnpm bindings:check` and verify the audience shape and existing permissions remain unchanged.
- [x] 2.4 Update only the typed IPC wrappers in `src/services/desktop.ts` for the changed payloads and results. Update affected generated-type fixtures including `projection-targets.test.ts`; test serialized variants, null results and large decimal revisions (T07–T09). Keep command names and event subscriptions unchanged.

## 3. Shared controls and localization

- [x] 3.1 Implement `IconButton.svelte` and local SVGs per design section 6. Verify all icon names render once, use the button as their only tab stop and block disabled clicks, keys and drag (T10, T11).
- [x] 3.2 Extend `locale.ts` with paired action, target, reason, error and status strings. Add Vitest cases for label composition, repeated occurrences and long translations. Verify Polish and English names match hover and focus hints (T10, T12).
- [x] 3.3 Extend the existing delegated `Workspace.svelte` tooltip. Test viewport placement calculations and verify nested scroll, anchor removal, Escape, focus, hover, language changes and teardown in the operator WebView (T12).
- [ ] 3.4 Apply semantic colors, target sizing, spacing and wrapping in native CSS. Extend `theme.test.ts` to assert both palettes' contrast thresholds and measure actual hit areas and focus outlines at zoom extremes (T13).

## 4. Operator actions and feedback

- [x] 4.1 Replace queue-only selection and its automatic fallback in `OperatorView.svelte`. Remove the `ScreenMap.svelte` selection effect. Wire explicit preview requests, reveal, independent revisions, availability and recovery. Test reversed responses, retained drafts and preview publication from both buttons and Enter (T07, T08, T11).
- [x] 4.2 Wire title, Eye, Plus, Play and Pencil in `SongLibrary.svelte`, the append notice in `OperatorView` and stored occurrences in `SlideList.svelte`. Verify no editor or queue side effects on Play. Update the README library instructions and exercise them offline (T01–T03, T10).
- [x] 4.3 Wire queue and slide controls in `MeetingQueue.svelte`, using stable targets and existing queue edits. Add tests for first included selection, skipped previews, movement limits, invalid drop and focus recovery. Update README queue and keyboard guidance and verify against T04, T06, T11 and T14.
- [x] 4.4 Use the shared Plus and Play in `TextEditor.svelte` and shared Play in Preview and footer. Preserve the editor picker and dirty guard. Replace the queue-only footer statement in the README and test draft independence, Save and discard recovery (T03, T05, T15).
- [x] 4.5 Derive current markers, selection and delivery text from accepted state in `OperatorView`, source lists and `ScreenMap`. Add Vitest cases for every status row in design section 4. Document and verify waiting, partial, received, unavailable, stopped and masked states (T05, T09).
- [x] 4.6 Complete input guards and lifecycle cleanup across the operator components. Verify no duplicate invocation, listener, stale hint or action after teardown. Run `pnpm check`, `pnpm test` and `pnpm test:rust`; verify tests for existing layout, revisions and projection geometry still pass.

## 5. Integrated verification

- [x] 5.1 Run `pnpm verify`, `pnpm build`, `openspec validate direct-live-playback-and-icon-actions --strict` and `openspec validate --all --strict`. Record results by platform and check that locks, tool pins, permissions and bundled asset sources have no unintended changes.
- [ ] 5.2 Run the packaged offline rehearsal T16 and repeat the WebView checks T10–T15 with mouse and keyboard. Record platform, runtime, viewport, palette, locale and actual results in `docs/DESKTOP-VERIFICATION.md`. Distinguish software and virtual audience evidence from physical checks.
- [ ] 5.3 Run T17 with real displays and a physical trackpad. Record targets, dimensions, operating system, input device and observed results separately. Leave unperformed hardware checks open and explicitly unverified.

## Acceptance criteria

All scenarios in both deltas are required. The following checks define a passing implementation; assess each with the referenced cases. A passing build alone supplies no interaction or hardware evidence.

| ID | Pass condition | Cases |
|---|---|---|
| AC1 | One click or one native activation requests the correct row target, with zero prerequisite preview actions, queue writes, dialogs or intermediate live frames. A same-target no-op emits no new frame. | T01–T04, T11 |
| AC2 | Each title and Eye opens the correct working preview. Both preview buttons and eligible Enter publish that exact part. Direct Play and live navigation leave the cue intact. | T03, T04, T08, T16 |
| AC3 | Preparation causes zero live frame changes. A full queue still allows library Play. Removed and skipped items cannot redirect publication. | T02, T04, T06, T14, T15 |
| AC4 | Current markers follow only the correct source and occurrence. No stale, preview-only, absent, masked or stopped output is reported as visible live content. | T05, T07–T09, T17 |
| AC5 | Every applicable action has the prescribed icon, order, target-specific accessible name and keyboard behavior. All other row actions are absent. Disabled actions dispatch zero commands. | T10–T12, T14 |
| AC6 | Targets meet size, gap and contrast thresholds in both palettes. Polish, English and expanded labels preserve action geometry at a given panel size. No clipping, overlap, lost focus or reset of saved layout occurs. | T12, T13, T17 |
| AC7 | Invalid actions preserve committed state. Uncertain actions recover without automatic replay. Existing offline storage, editor, rendering, routing and shortcuts remain usable. | T07, T08, T11, T15–T17 |

## Test and regression scenarios

Use an isolated local library, fresh demo session and original synthetic text. Create stored A with three occurrences `[opening, response, opening]`, B with the same title in another book and different text, and personal C with two explicit parts. Include an interior blank line, a literal `---` line in an imported part and a dense part exceeding 16 lines and 360 characters. Keep identities separate even where strings match. Queue A twice as Q1 and Q2, then B as Q3 when a case needs a populated queue. Reset fixtures between cases.

For automation use Rust unit tests with in-memory SQLite and existing Vitest tests for pure UI decisions. For rendered behavior use a packaged local WebView with synthetic fixtures and inspect the accessibility tree, geometry and command effects. Observe source, occurrence, preview, deck IDs/order, playing, blackout, live frame revision and receipts before and after each step. Count changed audience revisions separately from operator updates and polling. Record no private lyrics or user data.

### Functional and failure cases

| ID | Procedure | Expected result |
|---|---|---|
| T01 | Compare A and C via library title, Plus and result Play. Play B with Preview hidden and A staged. | Stored parts match byte for byte across paths; A's repetitions remain distinct. B alone becomes current. No draft conversion, implicit append or preview change. |
| T02 | Empty the queue, play A, navigate to both ends, then repeat with 5,000 queued slides. Try adding A with only one free slot. Test empty and oversized stored sequences. | No wrap or spill into queue. Full queue disables Plus and Repeat but allows Play. Overflow or invalid input yields no partial append, new frame or cursor change. |
| T03 | Preview A2, play A3 from its slide row, then Q2 from its header. Filter A out. Republish A2 separately using Preview, footer and Enter, resetting live to Q2 before each. Repeat with Q1 selected instead. | Direct Play targets only the clicked source. All preview paths restore exactly the staged occurrence and navigation sequence. Identical replay preserves confirmation. |
| T04 | Skip Q1's first slide, preview its third and play the header. Then play the third slide. Skip all Q1 parts; use Eye and try all publication paths. Include one part and play again. | Header starts at part 2, slide Play at part 3. Fully skipped entry stays inspectable. No skipped publication or fallback. Re-inclusion enables only eligible targets. |
| T05 | Play each source with no output, start virtual output, mask, change source, navigate, restore. Mask again, Stop, restore and play the stopped target. Delay a library Play read and separately test Stop from playing, Stop from stopped and blackout before resolving it. | No implicit output creation. Latest state appears on explicit start. Only black frames while masked or stopped. Restore alone never resumes Stop. A late read cannot undo Stop or bypass blackout. Explicit Play resumes. |
| T06 | Preview and play Q1, repeat and reorder a part, skip current, navigate, then explicitly play an included Q1 slide and remove Q1 during blackout. Remove all others, restore and append B. Also remove a preview-only entry while another plays. | Identity survives edits. Navigation uses revised order. Removal freezes only the active frame; preview clears only when its source disappears. No reassignment on append. Eye on the notice explicitly selects B. |
| T07 | Inject missing song, invalid index, stale queue ID, failed read, duplicate activation during a pending mutation and lost response after a committed append or Play. Deliver a newer snapshot before the command result. | Known failures leave state untouched. One accepted write, localized error, authoritative recovery, no replay, no stale marker. A failed recovery offers a read retry and keeps the dirty draft. |
| T08 | Delay A preview, select Q2 then B; return A last as success and as failure. Overlap an append. Clear a routed queue preview by removing it. Recreate the operator view. | Latest selection alone controls reveal and preview displays. Stale reads cannot replace it. Empty preview sends black, and bootstrap restores committed state without an extra publish. |
| T09 | Simulate two live routes plus preview. Deliver old frame, preview, first live and second live receipts in order. Change geometry, retire a route, fail screen refresh and replace the virtual instance. | Waiting, waiting, partial, then live. Prior revisions, geometry and instances never confirm the replacement. Unknown physical status blocks an all-delivered claim. |

### Interaction and regression cases

| ID | Procedure | Expected result |
|---|---|---|
| T10 | Inspect every surface in the action matrix with duplicate titles, repeated parts, one-item lists, omitted parts and empty preview. Compare visible icons, tab order and accessibility tree. | Exact context and order, one button per action, no nested targets or graphic tab stops. Labels identify source, position and any disabled reason. |
| T11 | Activate each action by pointer, Enter and Space with a different staged preview. Test held keys, IME, modifiers, editing, canceled presses, disabled controls and global shortcuts outside controls. | One intended action per valid activation; no native plus global double action. Disabled actions do nothing. Left/Right, Enter and B retain their documented scope. |
| T12 | Hover icon and padding, focus with Tab, move to the hint, press Escape, scroll nested lists, resize and remove the row. Switch PL/EN and use test-only labels three times normal length plus an 80-character unbroken word. | One current hint within viewport, no stale overlays, lost focus or button resizing. Disabled reasons and status translate. Slide content and operator choices persist. |
| T13 | Use 800 × 600 and 1170 × 760, narrow and wide tiles, Light/Dark/System and all pairs of 65%, 100%, 180% workspace and panel scales. Hide, restore, reorder, reset and restart. | Measure ≥32 × 32 logical px, ≥4 px gaps, ≥3:1 enabled icon/focus and ≥4.5:1 normal text contrast. Controls wrap, scroll vertically and remain reachable. Restore preserves preferences; reset returns defaults. No live revision change from layout. |
| T14 | Drag groups both directions, move slides, use Grip Up/Down and arrow buttons. Try cross-entry, cross-kind, self, canceled, panel and display drops. Remove focused first, last and sole entries. | Exactly one move per valid drop or step, no accidental click, target highlight cleared, invalid edits rejected. Focus follows moved item or next/previous/empty fallback on removal. |
| T15 | Park a dirty untitled Scripture draft on part 2. Use title, Eye, Plus and Play, then Pencil with Cancel, failed read and successful Discard. Exercise Save, duplicate detection, imported continuous text, separators, blank-line splitting and draft Play followed by typing. | Draft survives unrelated actions and failed replacement. Only successful explicit replacement discards it. Editor settings and references retain existing semantics. Published text stays frozen. |
| T16 | Offline, load sample, search without Polish accents, play from a result, queue another, stage a slide, publish, reorder, mask, remove, restore, stop and reopen virtual output. Switch targets and inspect dense then short slides. Restart. | Only explicit live actions change audience content. No operator controls leak. Canvas fit and boundaries match. Reopen respects Stop. Library and layout persist; fresh demo session returns on restart. |
| T17 | On physical preview and live displays with different dimensions, repeat T08 and T16. Pinch panels and workspace, change display mode, disconnect and reconnect live, then reassign explicitly. | Preview and live remain independent, text fits each target, pinch retains its owner, no audience content moves to the operator and no retired target is reported as delivered. |
