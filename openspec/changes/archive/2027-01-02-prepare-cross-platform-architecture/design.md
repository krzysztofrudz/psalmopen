# Design: Cross-platform architecture and portability

## Context

Baseline: `develop` at `fb1d9b2`. See the [proposal](proposal.md) for the 0.3.0 scope and the [desktop](specs/desktop-runtime/spec.md) and [song](specs/canonical-song-model/spec.md) deltas for acceptance. The audit found coupling in the source layout even where the running application already behaves independently.

| Area | Finding on `develop` |
| --- | --- |
| A01 | `displays.rs::route` handles Preview before monitor lookup, but reserves requests inside an async handler. Reordered starts can reverse intent even with correct completion checks. `Session` already validates occurrences, snapshots, review acceptance and Preview revisions. |
| A02 | `presentation_ipc.rs::Presentation` guards `Desktop { session, instance, creating, timeout }` with one mutex. The session already has no window handle. It exposes output status and confirmation in the operator snapshot. |
| A03 | `DisplayMode` uses Tauri's physical size and `Output` mixes a window label with frame accounting. Both `screens` and `output_frame` lock the map before presentation state. Two `screens` calls can await names or placement and update the same label out of order. |
| A04 | `library/export.rs` combines dialogs, writers and SQLite backup. `backup` drops an exclusive handle and reopens the selected path; `write_new` removes by path on error. Both can act on a replacement. `original` and `hex` already use `Write`/`Read`; import accepts `&str`. Recovery supports a missing `song_search` table. |
| A05 | `main.rs` wires the executable, including a special synchronous action dispatcher. `lib.rs` exposes `json_text`, `limits` and `song`. It is not the application entry point. |
| A06–A07 | `src/services/desktop.ts` exports 33 functions and two composed types, declares two injected window values and serves seven production callers. `AGENTS.md` explicitly requires that file. `README.md` documents the generated DTO workflow. |

### Overlap with other changes

`openspec list` reports six unarchived changes, including research absent from `openspec/STATUS.md`. Only `desktop-runtime` and `canonical-song-model` have consolidated specs. Add distinct guarantees to those two; editing a requirement introduced only by a pending change would impose an archive order.

| Change | Resolution |
| --- | --- |
| `establish-tauri-presentation-engine` | Its pending `desktop-runtime` delta modifies launch and native access. Leave those headings untouched. The consolidated main-only wording predates the audience, and the pending text predates physical projection. Preserve the actual restricted capabilities below; reconcile window roles when consolidating those changes. Keep the pending listener and platform checks separate. |
| `redesign-worship-workspace` | Keep `ScreenMap` responsible for physical assignment, refresh and disconnect handling. Preserve explicit reassignment and the distinction between stopping playback and closing output. Its Preview Play rule still covers contextual Play. |
| `adaptive-projection-font-size` | Reuse its logical geometry and fitting rules. Extend regression coverage to equal logical dimensions after a mode change. Leave `SlideCanvas`, reference sizing and projector verification with their owner. |
| `direct-live-playback-and-icon-actions` | Preserve shared Rust Preview, independent row Play and delivery checks. Its earlier file-specific `desktop.ts` guidance and the engine's local Preview description predate current boundaries. Migrate call sites together; retain the newer canonical snapshot and review rules. |
| `establish-offline-song-library` | Preserve offline search and append without publication. Follow the consolidated review and order rules where earlier notes suggest fallback. No need to wait for this completed change to archive. |
| `research-song-interoperability` | Research only. Reuse its distinction between retained originals and resolved playback; avoid format, replacement and reimport work. |

Recheck the current spec headings, service callers and command manifest before implementation and consolidation. If another change lands first, carry its behavior and tests forward and reconcile any duplicate guarantee in this pending delta before validation. Leave other checklists, historical evidence and archived changes intact. No other change's completion, archive, hardware or platform checks gate this work.

## Goals / Non-Goals

**Goals:** Make Preview decisions, frame calculations and data generation testable with ordinary Rust values and local fixtures. Keep Rust authoritative, native integration explicit and the Svelte 5 front end strictly typed. Preserve the current offline desktop workflow at every step.

**Non-goals:** No iOS, iPadOS or Android projects, SDKs, Xcode setup, NDK, Rust targets, mobile entry point, Swift, Kotlin, plugins, mobile UI or CI. No AirPlay, Google Cast or mobile HDMI. No desktop redesign, new features, persistence of meetings or sessions, synchronization or song model changes. No workspace split, extra crates, universal `PlatformService`, speculative traits, empty adapters or new dependencies. No release or version edits. Windows, Linux and physical hardware verification remain independent.

## Decisions

### A01 — Reserve Preview intent at IPC admission

Keep the main-only `route(command)` entry and `Option<PreviewState>` response. Follow `dispatch_presentation_action`: handle `route` once in the synchronous invoke dispatcher after the existing capability check. Decode the same `command: Routing` envelope before `respond_async`. Denied or malformed calls cannot reserve requests. Forward Identify, Assign and Detach to the existing asynchronous display operations without touching Preview. Keep `route` in the permission manifest and avoid a second generated dispatch path. This preserves wire names and privileges.

Under the existing presentation mutex, synchronously prepare every Preview variant at admission, **before scheduling any work**. Complete immediate selections under that guard or return an owned pending read with its reserved generation and validated target. Release the guard before responding or scheduling. The asynchronous worker must never reserve again. If already superseded on start, return `Ok(None)` without a read. Otherwise use `library::read_song` or `read_review` outside all session and display guards. Recheck the generation under the session guard before consuming the result, including errors, and commit in the same critical section. Keep Tauri handles and storage access in presentation IPC, with testable admission and completion decisions alongside `Session`.

Completion checks alone cannot distinguish a delayed start from a later intent. Test admission A then B with a channel holding A before its first poll until B commits. Separately start A's read before admitting B, then release A with success and failure. Cover stored and review A, immediate and asynchronous B, and assert B's identity, revision and authorization survive. Use no scheduler timing assumptions. A06 covers the separate case where A already committed before B was admitted.

- Preserve validation order: `Review` at index zero validates its ID before reserving; `Library` reserves before checking index zero and normalizing the ID. Other targets reserve and use the immediate selection path, including rejection of nonzero `Review` opens. Keep bounded IDs and the existing `arrangement-required`, stored-read and review errors.
- Keep `Queue` keyed by slide ID, `LibraryPart` by snapshot and index, `ReviewPart` and `AcceptParts` by current review revision. Preserve missing markers, independent occurrence identity, held-row restrictions and authorization of only the accepted snapshot. Reuse existing materialization limits.
- A superseded completion returns `Ok(None)` even on failure. Preserve re-selection and replacement revision rules, explicit black clearing on removal and independent Live publication generations. Do not query screens, mutate routes, publish, or wait for an audience to prepare Preview.

### A02 — Separate ownership within one critical section

Compose the managed state from `Session` and a private desktop `AudienceWindow` record containing instance, creation-in-progress and the timeout sender. Keep the existing `Presentation` mutex for both. Group lifecycle checks and transitions in testable methods; leave native effects in the desktop integration. Separate mutexes would introduce inconsistent combinations of instance and snapshot and another lock order.

`Session` retains only the output facts already needed for operator feedback (`OutputStatus` and current-frame confirmation), alongside domain state. It knows nothing about opening a WebView, labels, callbacks or clocks. Changing status clears confirmation and advances the operator revision on change; a current first receipt while active advances it once. Neither operation creates a Live frame. A changed Live frame resets confirmation; an identical action preserves it. Moving all delivery facts into the window would require reconstructing every operator snapshot and coordinating a second revision source.

1. Keep `presentation_action` admission synchronous after authorization and before `respond_async`. Reserve Live generations there, including Stop even when already stopped; blackout remains independent. Complete on the main thread, ignore superseded results and publish once for a changed frame.
2. Keep the main-thread opening reservation, guard against duplicate starts and existing windows, derive the instance from the opening operator revision, then create the hidden black window via `spawn_blocking`. Retain the creation guard until completion, even if output is retired meanwhile. Destroy a late window without showing it.
3. Arm the ten-second watchdog after successful current creation. Drop its sender on readiness or retirement. Recheck instance and opening status on the main thread when handling a timeout. Ignore retired destroy callbacks. Reject wrong labels or instances, retry readiness while creating or behind, and show only after a current report. Preserve active acknowledgements, active-only focus and failure paths for creation, null readiness, reveal and event delivery.
4. Retire state before hiding or destroying output. Keep `Stopped` distinct from `Unavailable`; playback Stop keeps output open. Preserve audience emission before operator invalidation and the final checked snapshot. Release state guards before awaiting, emitting or performing window effects. Where both map and session are needed, retain **map → presentation**; never acquire the map from a session transition.

### A03 — Keep one frame state per physical assignment

Add a small Rust module such as `projection_frame.rs` in the existing binary. It consumes plain physical width/height (`u32`), scale (`f64`), an `AudienceSnapshot` and an optional shown token. It uses existing `CanvasSize` and `ProjectionFrame` values. No Tauri or AppKit types, window labels, renderer or global state enter this module.

`displays.rs` converts monitors at the boundary, keeps name/position identity, role, label and a frame state per route, and chooses the session's Live or Preview snapshot. Preserve operator monitor exclusion, disconnect retirement and explicit reassignment.

Order refreshes in Rust. Label checks distinguish replacement windows but cannot order two observations of the same window. `ScreenMap` can discard an old response only after native effects have occurred.

1. At the start of `screens`, before monitor sampling or the first await, allocate a monotonic refresh number under the existing layout lock and capture assignment keys and labels. Keep this number separate from the window counter, public mode revision and frame token. Carry it through discovery and name resolution.
2. Serialize application of completed observations on the desktop main thread. In one non-yielding turn per assignment, check the captured key, label and refresh number against the newest observation already handled there. Discard older observations **before** any native resize, show, detach or receipt mutation. Record the newest number even for an unchanged mode or failed placement. Apply the same ordering to disconnect decisions; remove only the captured assignment. A newer unchanged mode must supersede an older pending resize.
3. Perform native placement in that turn without holding the map or session lock. Use the synchronous placement body directly on the main thread; avoid nesting an awaited main-thread dispatch. Recheck ownership and refresh number under the map lock before committing a successful change. A failure leaves the committed mode and receipt intact and allows a later fresh retry. Read frame state from committed assignments; keep existing frontend stale-response guards.

This orders side effects as well as commits without adding a mutex or holding a guard across an await. Test with simulated placement: pause A after sampling, finish B, acknowledge B, then deliver A. Check both the placement log and the resulting canvas, token, mode revision and receipt. Repeat with B observing an unchanged mode.

- Match the pinned DPI conversion: valid positive normal scale, physical dimension divided by scale in `f64`, `round()` then cast to `u32` and clamp each axis to at least one. Use the same result for `Screen.canvas` and frame delivery. Virtual and reference canvases remain 1920 × 1080.
- Start the mode revision at zero. Compare raw size **and** scale; increment once and clear the receipt only on a change. A logical-size comparison loses scale changes and round trips.
- Keep `revision:modeRevision:widthxheight`. An exact `shown` match records the content revision and returns `None`; otherwise send the current frame. Preserve the last acknowledged revision across content changes, deriving `confirmed` by comparing it to the current revision for that role. Never share receipts by token across routes. A blank Preview is an explicit black frame; `None` leaves the previous image in place.

### A04 — Resolve the destination before accessing the library

Keep the two Tauri commands and dialog callback in a desktop-facing library module such as `library/export_ipc.rs`. Validate the song ID first, preserve the suggested filenames, translate the selection into a local path, and return `Ok(false)` on cancellation before `run_access`. The frontend receives no new path argument or filesystem permission. Keep blocking database and file work inside the existing library access discipline.

`library/export.rs` keeps the ready/readable-recovery check, file operations and data writers without Tauri imports. Use `original` with a buffered writer and explicit flush. Preserve incremental copying of `source_fragment` and the nine typed hexadecimal fields of `psalmopen-legacy-row-v1`, including invalid UTF-8. Reject ready rows and unreadable recovery.

**Ownership through publication.** The chosen destination is never a working path. An existence check followed by open, rename or removal leaves a replacement race, even with a preceding identity check.

**SQLite destination checks.** For backup only, check for sidecars before staging and again immediately before step 3. Append `-wal`, `-shm` and `-journal` to the complete destination name (for example `backup.sqlite-wal`). A vacant database name can still have files that SQLite would encounter on reopen. Inspect each directory entry without following symlinks. Proceed only on confirmed absence. An existing entry, including a dangling symlink, or an inspection error aborts publication. Never open the selected database to probe it, delete or rename conflicting entries, or include them in staging cleanup. The operator can choose a fresh name.

1. Retain one private file handle throughout generation, publication and cleanup. Use an unlinked temporary file on macOS, `O_TMPFILE` on Linux and owner-only exclusive creation with no sharing on Windows. Do not rely on an identity comparison followed by another lookup of the working name.
2. Stream originals into the retained handle. For backup, use SQLite's backup API with a private `memdb` under existing library access. Step 64 pages until done; preserve busy/locked errors and explicit retry. Enable the pinned rusqlite `serialize` feature to write the finished image into the retained handle without reopening a path. Flush the writer and close SQLite before publication. This costs memory proportional to the database and has SQLite's 1 GiB `memdb` limit. Leave `parse(&str)` unchanged.
3. Publish from that handle with one atomic no-replace operation: `fclonefileat` on macOS, `linkat` through the process descriptor on Linux, or `FileRenameInfo` on Windows. Treat this as the commit point. Reject unsupported filesystems, cross-volume clones and existing entries including symlinks. Never fall back to copying, truncation or an overwriting rename.
4. On Unix release the anonymous file by closing it. On Windows request deletion by the same handle only on failure, then close it. Preserve the original failure and never unlink the selected path. Cleanup is best effort, with no crash-durability guarantee.

**Recovery fidelity.** Preserve schema version, rows and the exact existing index state. Open backup fixtures read-only without migration or rebuilding. Compare indexed results when FTS is available. Extend `v1_recovery_searches_polish_titles_when_fts_is_unavailable`: with `song_search` absent in both databases, register the existing recovery fold function on the copy and compare bounded title/number fallback searches for `laska`, `zolc` and `9`. Keep the source in latched read-only recovery.

### A05 — Keep the desktop entry point

Only adjust module declarations, handler paths and the synchronous `route` dispatch required above. Preserve `--virtual-audience`, the local page guard, dialog plugin, app-data database path, managed state, operator creation, main-window destruction exit and custom action dispatch. Moving startup to `lib.rs` or splitting CLI parsing for one flag would expand the change without removing a dependency from shared logic.

### A06 — Split the typed client by operation

Dependency direction: Svelte views and diagnostics → domain services → `ipc.ts` → Tauri core/event APIs. Domain services import generated DTOs directly as types. No service imports a component, another domain service or a barrel file. Keep `src/main.ts` as the existing window-label selection boundary. It grants no permissions.

| Service under `src/services/` | Responsibility and consumers |
| --- | --- |
| `ipc.ts` | Single production `invoke` and `listen` import site. Expose typed invocation and the existing subscription helper with handled asynchronous unlisten. No domain state or duplicated DTO definitions. |
| `application.ts` | `getAppInfo` and `onAppInfoRequested` for `diagnostics.svelte.ts`. |
| `library.ts` | Search, song text, preparation, save, staged import and inspection, copy, retry, index rebuild, original export and backup for `SongLibrary` and `TextEditor`. |
| `presentation.ts` | Operator bootstrap, snapshot, change signal, actions, queue edits, `enqueueSong`, `selectPreview`, `previewText`, page assembly and both loaded types for `OperatorView` and `TextEditor`. Enqueue returns a hydrated presentation, so it belongs with the page streams. |
| `projection.ts` | Virtual start/stop and focus, audience snapshot, updates and readiness, physical `outputFrame` and injected audience/badge declarations for `OperatorView`, `AudienceView` and `Projection`. |
| `displays.ts` | `screens` and the non-Preview `route` subset for `ScreenMap`. The Preview service calls the same wire command with its own typed variant and nullable response. |

Retain three independently serialized streams for queue, Preview and draft. Keep active checks before and after each read, recovery after rejection, null-page bootstrap refresh and reuse only of complete, revision-matched collections. Never replay a mutation to recover missing pages. Keep the 1 MiB wire limit and envelope allowance, decimal revisions compared with `BigInt`, and independent UI guards for snapshot, queue, Preview, search, draft and screen requests.

Preserve `app-info-requested` and `operator-changed` as empty signals and `audience-changed` as the audience snapshot. Subscribe before initial reads. Views retain Runes state, post-render acknowledgement, polling and cleanup, including late registration. Keep injected values read at use time. Migrate `desktop.test.ts` and all consumers, then remove `desktop.ts`. A permanent facade would hide ownership and encourage cycles.

#### Reconcile a committed Preview after the latest selection fails

`OperatorView.openPreview` currently skips recovery for known errors. At review revision R, Rust can commit selection A at R+1 while the operator is still loading A's slides. B then uses R, cancels A's local page consumer and fails with `Stale preview`. Rejecting B leaves A committed, so retaining the operator's previous R would disagree with the assigned Preview display. Admission ordering cannot recover a discarded response.

1. If the **current** selection fails (including known errors) or yields no complete state while still current, keep Preview pending and reconcile by reading `loadOperator()` through `operator_bootstrap` and revision-matched pages. A superseded or disposed request exits silently. Use the existing localized diagnostic for B. `operator_snapshot` lacks Preview; waiting for a change event alone cannot establish the selection.
2. Ensure the bootstrap used for this reconciliation starts after B settles. An earlier in-flight recovery cannot satisfy that requirement by itself. Reuse the page loader and independent revision checks; accept a complete, authoritative empty Preview as valid. Never issue another `route`, accept parts, enqueue or publish as a recovery action. Do not replay A's reveal or focus callback.
3. Keep the read scoped to the current request and mounted view. Recheck after awaits and before updating state, errors or pending flags. A newer C owns those effects; an old read cannot overwrite C or clear its loading state. Keep Preview-dependent publication, acceptance and snapshot-based actions unavailable until reconciled. Give library and review part titles and eye buttons the same accessible reason during reconciliation and after a failed read. Preserve independent queue selection, Live controls and the draft. If the read fails, expose the existing retry affordance for a fresh read only, without an automatic retry loop or duplicate subscription.

### A07 — Document the boundary and keep authority local

Update `AGENTS.md` with the IPC move in the same implementation stage. Keep the Rust DTO → ts-rs → checked-in TypeScript workflow, strict typing and thin commands. Describe the dependency rules and examples in the README's project layout and IPC guidance. Shared logic must be independent of native monitor, window and dialog APIs; keep presentation state independent of output lifetime. Preserve offline operation and local data ownership. Consider future mobile reuse when choosing inputs, and introduce platform code only for a current need. Mobile implementation and verification are future work.

Keep `build.rs`'s 30 commands, registered handlers, generated permissions, configured capabilities, CSP and navigation restrictions aligned. `main` retains operator commands and listen/unlisten; `audience` has snapshot, readiness and listen/unlisten only; `projection-*` has only `output_frame` with a route-label check. Badges, unrelated labels and remote origins gain no access. Keep operator data out of events. No generated binding changes are expected.

## Risks / Trade-offs

- **Late starts, reads or callbacks overwrite newer intent** → Test reversed starts and completions separately, including failure, Stop and replacement instances, with deterministic inputs and no wall-clock waits.
- **A lock inversion or premature reveal freezes or exposes output** → Review both nested lock sites and every effect boundary. Separate transition tests from native runtime evidence.
- **Identical tokens across independent routes falsely imply delivery** → Test simulated routes with equal numeric revisions and sizes, stale receipts and mode round trips. Only current Live targets count toward Live delivery.
- **A stale resize rolls back a newer receipt** → Reject stale observations before native effects and verify simulated placement and mode history on the same label.
- **A competing writer replaces a destination** → Pause backup during work, create and replace a sentinel at the selected path, then resume through both publication and injected failure. Assert replacement identity and bytes survive. Test an unsupported publication operation and cleanup after successful publication as well.
- **A SQLite sidecar appears during staging** → Repeat the sidecar checks after closing the staged database. Atomic no-replace publication protects the database name alone. It cannot prevent another process from creating a sibling after the final check.
- **Private staging cannot be created or published** → Report an error without weakening exclusivity. The chosen filesystem may lack hard links or deny cleanup. Keep fixtures disposable and check for owned leftovers.
- **A service split compiles despite changed payloads or permissions** → Compare mock calls and serialized responses, generated bindings, command registration and the production authorization matrix. Type generation alone does not check command names or access.

## Migration Plan

1. Characterize contracts and critical ordering on the implementation baseline. Move Preview first, then isolate virtual lifecycle under the same lock.
2. Extract physical frame logic and separately move dialog integration. Make A05 wiring edits alongside the relevant extraction. Keep the current client operational throughout.
3. Introduce the shared transport and contributor rule together. Move each group with its callers and tests; keep remaining functions usable in `desktop.ts` until the last move. Check imports, then remove it.
4. Finish guidance, verify software and record only the evidence collected. Each stage must build and pass its focused checks before proceeding.

Rollback is per stage, restoring each changed call site and its implementation together. Restore the IPC rule with the client if reverting the split. No data migration, session conversion, feature flag or compatibility bridge is needed.
