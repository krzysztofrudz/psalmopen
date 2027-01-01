# Tasks

## 1. Recognize and resolve VideoPsalm orders

- [x] 1.1 Add synthetic strict and legacy JSON fixtures and a short marker reference. Reproduce the ignored `Sequence` baseline and assert the unchanged VP3 behavior, duplicate-key rejection and exact source IDs.
- [x] 1.2 Read raw `Sequence`, `Tag` and `ID` in Rust. Implement bounded positional matching and unique-reference resolution. Verify VP1–VP2 with exact source indices, equal and differing refrain text, absent initial IDs and an unused section.
- [x] 1.3 Reconcile coexisting order fields and route invalid or uncertain mappings to review. Verify VP4–VP5 including bilingual duplicates, blank parts, quoted numeric markers, `V102`, null, conflicting and equivalent orders.
- [x] 1.4 Enforce all existing input, staging, metadata and expansion budgets. Verify VP6 at both boundaries, instrument rejected expansion and confirm reservation failure leaves the batch uncommitted.

## 2. Store canonical songs and preserve originals

- [x] 2.1 Feed resolved indices into the canonical adapter. Test VP1–VP2 through a persistent database, FTS rebuild, Preview, queue and Live; assert distinct occurrence markers and search for unused lyrics.
- [x] 2.2 Verify VP7 on temporary databases with mixed records. Test cancellation, ready-only import, retained originals, export after restart, blocked playback, corrected personal copies and collision with a pre-change import. Document the no-overwrite limitation in the import guide.
- [x] 2.3 Map supported `Key` and raw `Capo` values and count unsupported fields accurately. Test VP8–VP9 across reload and projection, including −2, −1, 0, 24, 25, fractional and exponent tokens, and excessive keys. Document supported metadata and exclusions.

## 3. Explain decisions to the operator

- [x] 3.1 Expose bounded per-song review reasons and field locations through existing inspection and preview IPC. Regenerate bindings with `pnpm bindings:generate` if DTOs change. Verify pagination, callback budgets and `pnpm bindings:check`.
- [x] 3.2 Separate unmapped field counts from skipped and held song counts in both locales. Test VP7–VP9 in the operator UI, including both confirmation paths and cancellation. Update the README with a synthetic example and expected counts.

## 4. Verify the complete import path

- [x] 4.1 Run an offline comparison against the three authorized local books in isolated temporary profiles when available. Record aggregate per-book ready, review, skipped and warning counts, explain differences from the baseline and check representative occurrence traces. Record unavailable source playback or missing files explicitly. Keep source content and databases outside Git.
- [x] 4.2 Run `pnpm verify`, `pnpm build` and `openspec validate --all --strict`. Record results and outstanding compatibility limits in the desktop verification report, separating automated, native application and physical hardware evidence.
