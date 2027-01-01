# Internal song contract · draft-1

[JSON Schema](song.schema.json) describes one canonical payload. It is an offline development contract. It does not declare a public file type, a real VideoPsalm export format or an existing Rust API. All example text is synthetic.

## What to open first

| Example | Expected result |
|---|---|
| [orders](examples/orders.json) | Four searchable definitions, two arrangements. Long projects v1 c v2 c. Short projects c v1 v2 c. The unused v3 stays searchable. Both orders are synthetic test choices. |
| [personal](examples/personal.json) | Two source-order slides. An internal LF stays inside the first slide. |
| [legacy](examples/legacy.json) | Two identical texts, two distinct occurrences. No inferred refrain. |
| [variants](examples/variants.json) | Selection required. The pl choice retains an instrument marker but projects only intro and pl. The en choice projects en. No fallback from one v1 variant to another. |
| [split](examples/split.json) | Five slides. Positions are (0,0), (0,1), (1,0), (2,0), (2,1) in order-position and within-section coordinates. |

## Validation sequence

1. **Transport.** Apply [the design limits](../design.md) before constructing unbounded input. Parse UTF-8 without fetching anything. Detect duplicate member names at every nesting depth after escape decoding, including duplicates formed by a legacy adapter. Treat them as fatal, even when values agree. A generic pre-parsed map can no longer detect them.
2. **Schema.** Use Draft 2020-12 and local references only. The schema ID identifies this draft. modelVersion is required. Core objects are closed. No extension bag exists in draft-1. Reject unknown versions and native fields. Unknown foreign fields require a warning before mapping. Never silently downgrade or present a partial conversion as lossless.
3. **Content.** Require a trimmed nonblank title at admission. Normalize CRLF or CR to LF in text, preserve internal whitespace and reject empty or whitespace-only slides. Reject blank credit names, symbols, arrangement names and source identifiers. Treat source identifiers as opaque. The language pattern is a bounded tag subset. It does not establish language registry validity. Preserve supplied tags and distinguish unspecified values.
4. **Meaning.** Section IDs are unique per document. Arrangement IDs form a separate unique set. Every order reference and default resolves exactly once. Repetition in an order is intentional. Check all alternatives including unselected ones. Without arrangements, require only lyric sections with a single shared language and transliteration combination, including the all-unspecified case. Adapters resolve ambiguous source names before assigning local IDs. A document with several arrangements and no default is valid but awaits selection.
5. **Positions.** A slide string is exactly one authored slide. A line break within it does not split a slide. Chord anchors are deferred until an adapter needs them. Preserve plain text, report unsupported notation and never infer positions. Instrument markers carry no slide or audio data. Any unsupported musical details require an explicit loss warning. Count projected slides and lyric bytes before expansion. Every arrangement must project at least one slide.
6. **Resources and state.** Apply aggregate limits from the design, including metadata and repeated title bytes. Return a specific reason and path without echoing private text. Keep local IDs, revisions, active choices and generation tokens outside the payload. On failure expose no partial song, search row or live effect.

## N1 · wire tokens

The only numeric payload field is music.capo. Draft 2020-12 tests mathematical integers and cannot preserve spelling. Require plain decimal integer tokens before conversion to values. Permit 0, positive digits without a leading zero and negative nonzero integers. Reject -0, fractions and exponents at the transport layer. Then enforce the schema range from -1 to 24 and use a signed Rust integer. Both validation paths must check the same original UTF-8 bytes before a generic JSON parser can change the spelling. In particular 0.0 and 1e0 can satisfy the schema alone but fail the combined contract. Never cast, round or stringify to make an input fit. Raw input vectors in [wire-cases.json](wire-cases.json) replace the entire music object of the personal example with a capo member whose token is injected verbatim. Never parse and reserialize those token strings before testing. Foreign adapters convert only confirmed source values.

A future annotation adapter must count Unicode scalars after LF normalization. For the input A followed by CRLF and U+1F600, the boundary at the end is 3. This is a future regression example only. Draft-1 rejects any chord anchor field.

## Rust reader and schema verification

The internal Rust reader lives in [`src-tauri/src/song.rs`](../../../../../src-tauri/src/song.rs). It checks the borrowed JSON and budgets before typed deserialization, including empty and whitespace-only lyric tokens. A regression with 2.5 million empty slide tokens checks that rejection occurs before deserializing `Draft`; the isolated macOS test peaked at 12,206,080 bytes RSS. Structural diagnostics report a schema path and a fixed error category; unrecognized keys are shown as `<member>` and source values are not echoed. The canonical reader and the library share the bounded JSON string decoder.

The reader validates every arrangement and exposes indexed definition text and resolved lyric occurrences separately from the retained draft metadata. Library v2 uses that reader for admitted documents, migration, indexing and the existing playback commands. The operator's snapshot identity and exact occurrence actions are still tracked in group 4.

Rust tests replay all 30 cases and all 10 raw tokens; the independent structural check is `python check_schema.py` from this directory with `jsonschema==4.26.0` (MIT) installed in a local test environment. The script uses the Draft 2020-12 validator and the same plain-integer grammar on injected tokens before JSON parsing. The application adds no dependency: it reuses Serde and serde_json (MIT or Apache-2.0), and no schema or fixture is fetched at runtime.

## How to replay cases

[The 30 vectors](cases.json) start from a fresh copy of the named example. For each entry in set, split the path on dots. Numeric components index an array from zero. Replace the final property or array element with the supplied JSON value. A final object property may be new. Empty set leaves the example unchanged.

| expect | Meaning |
|---|---|
| valid | Structural and semantic checks pass. An arrangement selection may still be required. |
| schema | Reject structurally. |
| section-id, arrangement-id | Duplicate local identifier in the corresponding collection. |
| reference, default | Unresolved section or arrangement. |
| blank | Empty visible content. |
| implicit, no-slides | Implicit order is unsafe or an explicit arrangement has no audience slide. |

Additional byte-level checks cannot be encoded as ordinary parsed objects. Feed a raw duplicate title key, a title key repeated with an escaped letter and duplicate nested section keys into the reader. Each must fail before schema validation. Generate the 512-reference payloads specified in B3 and an order with 513 references. Avoid allocating the large expanded strings in order to test the guard.

## Evidence at proposal time

The schema passed the Draft 2020-12 meta-schema check using Python jsonschema 4.26.0. All 30 vectors matched their expected classifications in a separate offline probe. Thirteen failed structural validation. Of the 17 structurally valid cases, eight failed targeted semantic checks and nine passed. Ten separate raw numeric token cases matched their expected outcomes. The probe also distinguished two repeated refrain positions, checked the five-slide expansion, accepted 131,072 lyric bytes, rejected 131,584 bytes and rejected 513 explicit references.

These are specification checks. The probe covered the listed examples and targeted predicates only. Duplicate-key handling, aggregate memory, migration, Rust behavior, UI gestures, actual imports, platform builds and physical output remain implementation checks.


## Revision 2 evidence

An isolated SQLite 3.55.0 probe used the v1 table and FTS definitions, synthetic records and minimal state columns. It verified transaction rollback after a simulated failure, two ready rows plus an intact 161-character review title, a searchable held order with 512 references, reopen and three repeated version checks. This tests the storage strategy only. It does not execute the Rust migration, UI recovery or IPC limits.
