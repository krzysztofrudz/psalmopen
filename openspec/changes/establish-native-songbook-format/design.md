# Design

## Context

The [internal draft](../archive/2027-01-01-establish-canonical-song-model/contract/README.md) describes a single revision. The [interoperability research](../research-song-interoperability/research.md#schema-boundary) separates schema checks from semantic checks. The current importer expects VideoPsalm `Text` and `Songs`; the original writer handles review data. SQLite IDs, source keys and presentation snapshots have local meanings.

## Goals / Non-Goals

**Goals:** Let independent clients author v1 files, make every successful export importable into an empty library, and keep repeat imports predictable across containers.

**Non-Goals:** Synchronization, destructive updates, automatic text matching, recovery of unsupported source fields, database restore and public support for the archived draft.

## Decisions

### Public contract

Publish `docs/formats/v1/{song,songbook}.schema.json` with immutable `$id` values `urn:psalmopen:song:1` and `urn:psalmopen:songbook:1`. Bind the book's item reference to the song schema locally. Suggest `.song.json` and `.songbook.json` for easy inspection with ordinary JSON tools. Recognize files by their root members.

Use the envelopes in the [specification](specs/native-songbook-format/spec.md). Derive the closed `song` object from the archived section, arrangement and metadata definitions. Map public fields explicitly, including song number and the text interpretation needed for VideoPsalm inline formatting. Allow only public provenance needed to reproduce authored meaning. Omit internal `modelVersion`, local source locators, raw imports and operator preferences. Encode the authored default separately from a temporary arrangement choice. Version the document independently of SQLite and internal model revisions. Reject unknown versions; publish a new schema ID for incompatible changes.

Direct serialization of stored rows would expose private fields and couple external authors to migrations. Flattening to slides would discard unused definitions and arrangement identity.

### Offline validation and dispatch

Bound reads to 8 MiB plus one overflow byte and enforce existing depth, staging and expansion limits. Inspect root keys with duplicate detection before mapping. Reserve `psalmopen.*` format markers and native envelope signatures for strict parsing, including after any legacy syntax recognition. Reject ambiguous roots and malformed native input. Keep legacy repairs inside the VideoPsalm adapter.

Use strict Rust types and raw token checks with canonical validators. Test structural parity against a local Draft 2020-12 validator and the published examples; record semantic-only failures separately. A schema alone cannot check references, integer spelling or expanded performance costs. Resolve only bundled references. Report bounded field paths and entry indices without logging lyrics.

### Identity, books and confirmation

Persist a unique portable UUID v4 per shareable song. Assign existing rows IDs during migration and preserve imported IDs on acceptance. An independent personal copy receives a fresh ID. Titles and local row numbers collide across libraries. Compare validated public payloads by value, ignoring object key order and retaining array order, whitespace within lyrics and repeated references.

Keep named collections and ordered membership separate from song identity and original source ownership. Expose existing source books as export scopes in stored source order where available, otherwise stable local row order. Use selection order for a new collection. On import reuse a collection with the same name and ordered IDs; distinguish different same-name collections in the UI without changing the exported name. A skipped conflict contributes no member. Show the resulting membership before confirmation and create no empty collection.

Stage bounded results in Rust with a review token. Compare against current rows again inside the write transaction. Commit new songs, IDs, memberships and search entries together. Reject a stale decision and request fresh review. Automatic replacement would violate the canonical no-overwrite guarantee.

### Desktop workflow

Keep dialog selection in thin Tauri commands. Pass bounded IDs, tokens, decisions and paged diagnostics through generated bindings and `src/services/library.ts`. Expose single, selected and whole-book actions in the regular library with English and Polish labels. Show count, name and exclusions before confirmation; require explicit reselection to remove blocked rows. Disable writes during recovery. Keep existing original and backup actions separate.

Read the complete requested scope from one consistent snapshot. Serialize within the input budgets, validate the resulting bytes with the native reader, then reuse exclusive staged publication. A direct write could leave a partial or overwritten destination. Report cancellation separately from failure.

## Risks / Trade-offs

- Large books can exceed v1 limits → identify the limit and offer smaller selections without silently splitting a book.
- Independently imported VideoPsalm copies can have different portable IDs → explain identity-based matching and preserve both.
- Schema and runtime checks can drift → run shared synthetic fixtures in CI, including valid structure with invalid references.
- Repeated explicit conflict copies can accumulate → default to skip and disclose each new copy in the review.

## Migration Plan

Add identity and membership tables in a versioned SQLite transaction. Verify uniqueness, foreign keys and row counts before advancing the database version. Test reopening after success and injected failure. Roll back failed migration as a unit and retain read-only recovery. For a release rollback preserve the upgraded database separately and restore a verified pre-upgrade copy before launching an older binary; later edits require separate preservation.
