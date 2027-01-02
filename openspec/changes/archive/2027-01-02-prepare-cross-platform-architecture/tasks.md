# Tasks: Cross-platform architecture and portability

Use the [design](design.md), [desktop delta](specs/desktop-runtime/spec.md) and [song delta](specs/canonical-song-model/spec.md). Keep each group buildable. Run `pnpm test:rust` after each Rust group and `pnpm check` and `pnpm test` after each frontend move. Check off work only after its checks pass. Use synthetic data, temporary files and simulated display modes.

## 1. Establish the compatibility baseline

- [x] 1.1 Compare the current consolidated and pending headings with the design's overlap table. Verify both deltas still add distinct guarantees and no other change or archive must be edited.
- [x] 1.2 Compare `build.rs`, handler registration including `presentation_action`, capability files and production CSP with the design. Capture the command, event and window access baseline for the final comparison; run `pnpm bindings:check`.
- [x] 1.3 Run existing Rust and frontend suites. Extend serialization and mocked client tests for missing coverage of tagged Preview targets, string revisions, nullable results and the three event payloads; verify them against the unsplit client.

## 2. Order Preview decisions and reads (A01, A05 dispatch)

- [x] 2.1 Isolate immediate selection and pending read preparation alongside the session. Unit-test all six targets, initial index restrictions, ID validation order, missing slides and stale snapshot or review tokens without a monitor or WebView.
- [x] 2.2 Dispatch `route` once after authorization and reserve Preview generations synchronously before `respond_async`. Move reads to presentation IPC without re-reserving or holding guards across awaits. Verify denied and malformed calls cannot reserve, non-Preview variants still route unchanged, and current read errors keep their mappings.
- [x] 2.3 Use channels to admit A then B and start A's work only after B commits. Separately reverse completion of already-started reads with success and failure. Cover stored and review A, immediate and async B. Assert `None` for stale A, no stale error, unchanged B identity, revision and authorization, and no Live, delivery, blackout or queue changes.
- [x] 2.4 Exercise repeated occurrences, held-order inspection, acceptance, replacement and removal with the playback and library fixtures. Verify exact snapshot publication, blocked stale approval, bounded pages and explicit black Preview clearing.

## 3. Isolate virtual audience lifecycle (A02)

- [x] 3.1 Group instance, creation guard and timeout sender in desktop-only state under the existing presentation mutex. Unit-test status, first and duplicate receipts, and operator versus Live revision changes with no native window.
- [x] 3.2 Route creation, destruction and timeout callbacks through instance checks. Simulate duplicate start, close during creation, late completion, ten-second timeout, cancellation and replacement; verify stale callbacks cannot affect the current instance.
- [x] 3.3 Preserve hidden creation, readiness retry, active-only focus and retirement. Test stale revision, wrong instance, null readiness, creation, reveal and emission failures and explicit reopen to the latest stopped or masked frame.
- [x] 3.4 Run the reversed IPC admission regression and delayed publication tests across Stop, blackout, navigation and direct Play. Review main-thread sequencing, audience-before-operator notification, map-before-presentation locking and guard release before effects.

## 4. Extract physical frame computations (A03, A05 wiring)

- [x] 4.1 Introduce the plain Rust mode and frame state in the existing binary. Test integer and fractional DPI, half-pixel rounding, minimum dimensions and parity with the previous conversion on valid scales.
- [x] 4.2 Move token generation and acknowledgement into that state. Assert the exact token format, unchanged mode, scale-only and resolution changes, identical logical dimensions, mode round trips, stale content, exact matches and duplicate receipts.
- [x] 4.3 Connect `screens` and `output_frame` to the same calculations. Number refreshes before sampling, order native effects and commits in Rust, and check assignment identity. Test independent Live and Preview receipts at equal revisions, black clearing, retired labels, replacement during resize and stale disconnects.
- [x] 4.4 Simulate two mode changes on one label: pause A, apply and acknowledge B, then finish A. Assert no stale placement, mode revision, token, canvas or receipt change. Repeat with unchanged B and failed placement followed by retry. Run projection target, layout and delivery tests for reference sizing, partial delivery and Preview isolation; check native APIs stay outside frame logic.

## 5. Separate local destinations and export work (A04, A05 wiring)

- [x] 5.1 Move save dialogs, path conversion and thin commands to desktop integration and update handler paths. Test ID validation, unchanged suggested names, cancellation before database access, conversion errors and `true` only after successful completion.
- [x] 5.2 Keep original generation independent of dialogs. Compare retained fragments byte for byte and decode legacy hexadecimal fields including malformed UTF-8. Test ready-row rejection, readable and unreadable recovery, and unchanged text import fixtures.
- [x] 5.3 Stage both outputs privately on the destination filesystem, finalize writers and SQLite, publish atomically without replacement and clean up only owned work files. Test existing entries, unsupported publication, write and flush errors. Pause backup mid-work, create and replace a sentinel at the selected path, resume to collision and separately inject failure. Verify replacement identity and bytes survive both paths and cleanup never unlinks the selected path.
  - For SQLite backup, check destination sidecars before staging and immediately before publication. With the database path vacant, test each suffix (`-wal`, `-shm`, `-journal`) in a temporary fixture, both present initially and introduced during paused staging. Cover a dangling symlink and an inspection error. Assert failure, no published database, unchanged sidecar entries and bytes, and cleanup confined to owned staging files.
- [x] 5.4 Reopen normal and recovery backups read-only. Compare integrity, schema version, rows and indexed results when available. Extend `v1_recovery_searches_polish_titles_when_fts_is_unavailable` to verify missing `song_search` and matching fallback results for `laska`, `zolc` and `9` on source and copy. Verify a busy step permits explicit retry without repair, migration or source writes.
- [x] 5.5 Review `main.rs` and `lib.rs` against the baseline. Verify only required wiring and `route` dispatch changed, `--virtual-audience`, local navigation, plugin and library setup, operator exit and synchronous action admission remain intact, and Rust tests pass.

## 6. Introduce the IPC boundary and contributor rules (A06–A07)

- [x] 6.1 Move invocation and subscription handling into `ipc.ts` and use it from the remaining client. In the same step replace the `desktop.ts` rule in `AGENTS.md`. Verify only the transport imports production core/event APIs and rejected asynchronous unlisten is handled.
- [x] 6.2 Document the Rust ownership, native boundaries, offline local data, independent session lifetime and future-only mobile direction in `AGENTS.md` and the README. Check that guidance rejects speculative adapters, retains thin commands and describes generated contracts accurately.
- [x] 6.3 Move diagnostics to `application.ts` with its consumer. Run diagnostics tests for both event orders, retry, remount, late listener registration and failed cleanup; verify one active subscription.
- [x] 6.4 Move library operations with `SongLibrary`, the save call in `TextEditor` and corresponding service tests. Check search offsets, import tokens and cancellation, inspection indices, preparation, recovery, export and backup argument and result shapes.

## 7. Complete the domain service migration (A06–A07)

- [x] 7.1 Move output operations and injected window declarations to `projection.ts`. Update `OperatorView`, `AudienceView` and `Projection`; verify virtual commands, instance and revision arguments, audience payload handling, badge isolation, post-render receipts and polling teardown.
- [x] 7.2 Move discovery and non-Preview routing to `displays.ts` with `ScreenMap`. Test assignment, identification and detach payloads, null responses and stale refresh rejection. Verify Preview is excluded from the display wrapper's type.
- [x] 7.3 Move operator operations, queue edits, enqueue, Preview, draft paging and both loaded types into `presentation.ts` with `OperatorView`, `TextEditor` and remaining tests. Check exact command shapes and distinct direct versus Preview publication. Reconcile a current failed or incomplete selection, including known errors and current null results, through a fresh bootstrap and complete pages. Verify superseded requests stay silent and failed reconciliation keeps Preview-dependent actions blocked until a successful read.
- [x] 7.4 Test the operator and service together with deferred pages: commit review A, pause paging, reject B on the old revision and discard A's response. Assert B's error and recovery of A's matching revision, part, slides and review restrictions without replay. Cover a newer C, teardown, failed read and explicit read-only retry. Retain tests for independent serialized streams, cancellation before and after reads, matching-page reuse, large decimal revisions, events before bootstrap and listener disposal during registration.
- [x] 7.5 Remove the obsolete client and migrate any remaining test imports. Search production and test sources for stale paths, cycles, direct component IPC and duplicate streams. Verify strict TypeScript, Runes consumers and all service tests; match README service guidance to the final import graph.

## 8. Verify integrated desktop behavior

- [x] 8.1 Run `pnpm bindings:check` and compare the complete generated file set, serialized DTOs, command arguments, nullable results, event names and payloads against group 1. Expect no drift; if Rust DTOs were touched, run `pnpm bindings:generate` and review the full diff before checking again.
- [x] 8.2 Compare the production ACL, handlers, CSP and navigation guard against group 1. Verify `route` and `presentation_action` still require authorized local `main` before admission. Check audience snapshot/readiness and listen/unlisten only, assigned projection frame access only, and denial for badges, unrelated labels and remote origins. Verify no new filesystem, dialog or event emission grants.
- [x] 8.3 Run `pnpm verify`, `pnpm build`, `openspec validate prepare-cross-platform-architecture --strict` and `openspec validate --all --strict`. Record the host and actual results; verify unchanged versions, lockfiles, dependencies and tool pins.
- [x] 8.4 Exercise a local offline rehearsal using the sample and virtual audience: start, show Preview with output closed, direct Play, publish Preview, mask, Stop, close, reopen and exit. Check the CLI opt-in separately and record actual software and local runtime evidence in `docs/DESKTOP-VERIFICATION.md`.

Completion requires no mobile SDK, mobile target, Windows or Linux verification, physical display, projector or other hardware test. Keep those independent checks outside this checklist. Do not claim hardware coverage from simulations or packaging.
