# Implementation handoff

The proposal and examples are ready for review. Check boxes only after executing the work and recording evidence. Implementation is a separate step.

## 1. Guard the current paths first

- [x] 1.1 Characterize the current 128 KiB fallback and independently test its replacement using B3. Align imported, manual and legacy title checks before materializing slides.
- [x] 1.2 Implement checked size preflight for definitions, arrangements, batches and separate playback lanes. Verify B1–B5 at exact and over-limit values with instrumentation for rejected allocations.

## 2. Canonical model and validation

- [x] 2.1 Add Rust types for the draft payload, local revision and resolved occurrence. Keep external identifiers opaque. Reject duplicate keys before mapping. Test N1 on all ten raw tokens in contract/wire-cases.json before converting to a value tree. Compare the Rust reader with the same lexical check followed by Draft 2020-12 validation.
- [x] 2.2 Enforce domain rules in contract/README.md. Run every contract vector against the Rust reader and matching structural cases against a local Draft 2020-12 validator. Record any dependency and license choices.
- [x] 2.3 Resolve choices, variants, repeated references and split slides. Index all lyric definitions once. Verify metadata round-trip and exclusion from audience output.

## 3. Library and backward compatibility

- [x] 3.1 Adapt existing manual and supported VideoPsalm inputs without adding a new importer or enabling source replacement. Preserve personal copy behavior and report unmappable fields. Test cancellation of a mixed import containing valid songs and review-only records.
- [x] 3.2 Implement idempotent legacy migration and atomic index rebuild. Test duplicate strings, failures, stable IDs, persistence, search without accents and repeat imports.
- [x] 3.3 Test M1–M4 on a persistent mixed v1 database. Isolate record errors, simulate storage failure, verify read-only recovery, explicit retry, export and personal copy.

## 4. Operator actions and presentation

- [x] 4.1 Add immutable snapshot and target identity in Rust. Regenerate typed IPC with pnpm bindings:generate. Reject stale actions at commit. Use independent queue and Preview pagination revisions so Live navigation does not invalidate their pages.
- [x] 4.2 Wire independent clicked-row and selected-preview actions. Expose a preparation choice only where required. Preserve existing behavior for simple songs and the existing queue controls.
- [x] 4.3 Bind current markers to playback identity and occurrence. Test P1–P6 with repeated refrains, blackout, Stop, race conditions, different revisions and variant selections.

## 5. Evidence before completion

- [x] 5.1 Run Rust and operator regression tests, pnpm verify, pnpm build and openspec validate --all --strict. Measure memory including IPC with a full queue and a concurrent replacement.
- [x] 5.2 Document actual software results, unresolved compatibility issues and separate hardware evidence. Keep real community files outside Git. Leave source replacement disabled pending a dedicated proposal.
