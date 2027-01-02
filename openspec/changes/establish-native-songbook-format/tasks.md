# Tasks

## 1. Public v1 contract

- [ ] 1.1 Derive `docs/formats/v1/song.schema.json` and `songbook.schema.json` from the internal draft. Check both against Draft 2020-12 and resolve the embedded song reference offline.
- [ ] 1.2 Document IDs, field mapping, versions, limits and semantic rules. Supply synthetic valid and invalid examples with expected results; run structural checks offline in CI and record compatibility and licenses for any added tooling.
- [ ] 1.3 Implement Rust conversion between public and canonical songs. Test variants, slide breaks, inline markup, defaults, attribution and exclusion of private fields against the examples.

## 2. Library identity and collections

- [ ] 2.1 Add a transactional migration for portable IDs and ordered membership. Document recovery and test upgrade, reopen, injected rollback and preservation of review rows.
- [ ] 2.2 Assign independent IDs to new local songs and copies, retain incoming IDs and expose source books. Test stable ordering, same-name collections and reusing a song across books.

## 3. Native import and export

- [ ] 3.1 Dispatch bounded files by root content. Test malformed native JSON, ambiguous roots, duplicate keys, numeric spelling, unsupported versions, limit boundaries and existing VideoPsalm fixtures.
- [ ] 3.2 Validate the full document and stage paged diagnostics. Test invalid final entries, repeated IDs and unresolved references without partial staging.
- [ ] 3.3 Implement review and transactional confirmation. Verify duplicate reuse, default skip, explicit copies, cancellation, stale decisions and index rollback after reopening.
- [ ] 3.4 Serialize a consistent selection or whole book and validate before exclusive publication. Test blocked rows, size overflow, cancellation, failed flush and destination races.

## 4. Desktop library

- [ ] 4.1 Add thin dialog commands and typed library services. Run `pnpm bindings:generate`, review generated DTOs and test IPC limits, cancellations and error results.
- [ ] 4.2 Add accessible English and Polish export actions. Verify keyboard selection, collection naming, filtered versus whole-book scope and recovery restrictions in UI tests.
- [ ] 4.3 Extend import review with counts, conflicts and resulting membership. Test both locales, stale review, retry and unchanged Preview, Live, blackout and queue.
- [ ] 4.4 Update the README with sharing instructions and links to the schemas. Verify the documented steps with synthetic files and distinguish sharing from recovery and backup.

## 5. Integration checks

- [ ] 5.1 Exercise single-song and book exchange between independent libraries, restart and re-export. Compare public values, ordered membership, unused-verse search, playback sequences and duplicate counts after repeat import.
- [ ] 5.2 Run `pnpm verify`, `pnpm build` and `openspec validate --all --strict`. Record offline file-dialog checks by platform separately from automated and hardware evidence.
