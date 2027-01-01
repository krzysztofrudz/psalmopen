# Evidence and mapping

## Current baseline

PsalmOpen develop at [ed738def](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/import.rs). The active [offline library specification](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/openspec/changes/establish-offline-song-library/specs/offline-song-library/spec.md) protects stored content on repeat import. The existing behavior is consistent with that constraint. Revision detection would extend it.

| Stage | Observed behavior | Consequence |
|---|---|---|
| [Read](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/import.rs#L63-L104) | Up to 8 MiB. Remove leading BOM, try JSON, then a targeted normalization pass. Empty book names fail. Invalid rows are counted. | Keep these safeguards. Do not repair arbitrary malformed JSON. A 128 KiB check covers the selected verse text, not the entire source record. |
| [Arrange](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/import.rs#L129-L171) | Empty texts are dropped. A fully resolvable sequence of at most 512 entries produces cloned text in performance order. An invalid sequence generally falls back to source order. | Unused definitions disappear on the successful path. Repeated occurrences lose their link. Check bytes of all definitions separately from expansion limits. |
| [Identity](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/import.rs#L96-L103) | Prefer song Guid, then ID, then lowercase title. Book identity is its display text. | Renaming a book can create duplicates. Similar titles and reused numbers may falsely suppress distinct songs. |
| [Write and search](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/mod.rs#L64-L139) | The transaction inserts songs and FTS rows. A conflict on book and source key increments duplicates. The index receives the flattened verses. | A corrected source is skipped. Omitted verses cannot be found. A new search representation should index definitions once. |
| [Playback](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/presentation.rs#L526-L547) | Each nonempty stored string becomes one slide. The queue is capped at 5,000 slides. | Preserve explicit text structure and project a bounded list of occurrences at the presentation boundary. |

## Source confidence

**VideoPsalm.** OpenLP's [test harness](https://github.com/tstephen/openlp/blob/438eb25a7cb969079efbb4bc716b7b42b8d39c5d/tests/openlp_plugins/songs/test_videopsalm.py) pairs [input A](https://github.com/tstephen/openlp/blob/438eb25a7cb969079efbb4bc716b7b42b8d39c5d/tests/resources/songs/videopsalm/videopsalm-as-safe-a-stronghold.json) and [input B](https://github.com/tstephen/openlp/blob/438eb25a7cb969079efbb4bc716b7b42b8d39c5d/tests/resources/songs/videopsalm/videopsalm-as-safe-a-stronghold2.json) with separate expected results. These are historical fixtures from a mirror. Both contain the same book and song identifiers and one song with four verses. The first verse has no ID. The others have 2, 3 and 4. Both have a BOM, bare keys and literal line breaks. The normalized records differ in verse text and the presence of Capo. The two samples provide one identity, so they cannot establish uniqueness across installations or prove a real edit history.

Neither file has VerseOrder or VerseSequence. [PsalmOpen sample data](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/sample.json) and the [Rust reader](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/import.rs#L15-L41) explain the local convention. Do not infer the meaning of an absent first ID or claim those sequence fields are universal. The [vendor transfer guide](https://myvideopsalm.weebly.com/blog/transfer-songs-from-one-pc-to-another) distinguishes songbooks in the Songbooks folder from agendas. The actual community container is unknown.

**OpenLP.** Its [VideoPsalm importer](https://github.com/tstephen/openlp/blob/438eb25a7cb969079efbb4bc716b7b42b8d39c5d/openlp/plugins/songs/lib/importers/videopsalm.py#L49-L135) normalizes legacy syntax, reads author and composer roles, handles themes, notes and media references and appends verses in file order. It may strip bracketed spans depending on chord settings. This can remove ordinary annotations. Avoid copying this heuristic. Use the original text as the reference when comparing results. Its [OpenLyrics converter](https://github.com/tstephen/openlp/blob/438eb25a7cb969079efbb4bc716b7b42b8d39c5d/openlp/plugins/songs/lib/openlyricsxml.py#L218-L258) writes version 0.8 in this revision. Record the version declared by an actual exported file before selecting a validator. [OpenLP export documentation](https://manual.openlp.org/songs.html).

**OpenLyrics.** Compare [0.8](https://github.com/openlyrics/openlyrics/blob/4df1f91e31d7c5a1b5411b7123d5bca8987272b0/openlyrics-0.8.rng) and [0.9](https://github.com/openlyrics/openlyrics/blob/4df1f91e31d7c5a1b5411b7123d5bca8987272b0/openlyrics-0.9.rng) using version-matched RELAX NG. Both support named verses and order. The latter also permits instrument references and repeated line groups. Unknown versions need a clear unsupported-version diagnostic. A missing instrumental target must not be interpreted as a lyric section. The pinned schemas were checked independently of OpenLP.

**OpenSong.** The [file specification](https://opensong.org/development/file-formats/) separates song XML from set XML. The [API](https://opensong.org/development/api/) documents repeated presentation tokens. Preserve meaningful line prefixes and section markers until a dedicated adapter is tested. This desk review does not establish a complete lyric grammar or file delimiter rules.

## Mapping to investigate in phase 2

A dash means no mapping was established from the reviewed evidence. An absent value must not be fabricated.

| Concept | VideoPsalm sample or convention | OpenLyrics | OpenSong | Proposed treatment |
|---|---|---|---|---|
| Source identity | Book Guid, song Guid, ID | Songbook name and entry | hymn_number | Keep source scope, display numbers and local IDs separate |
| Title | Book Text and song Text, Alias | properties/titles/title | title, aka | Distinguish book and song. Preserve alternate titles |
| Attribution | Author, Composer | authors/author and type | author | Keep roles when given. Retain unsplit credits when ambiguous |
| Rights | Copyright, CCLI | copyright, ccliNo | copyright, ccli | Retain verbatim identifiers and notices. No automatic merging by CCLI |
| Sections | Verses[].Text, optional ID | verse name, language, lines, br | lyrics | Retain source order, line breaks, language and optional roles |
| Arrangement | Absent in external pair, local VerseOrder or VerseSequence | verseOrder | presentation | Resolve explicit references separately. Allow repeats and omitted definitions |
| Layout | Literal line breaks | lines groups, optional breaks | lyrics and style | Separate text lines from slide boundaries. Flag unsupported layout |
| Musical details | Capo in one sample | key, chords, optional repeat in 0.9 | key, capo, tempo | Preserve supported details or report a loss. Never project raw annotations by default |
| Notes and media | Memo1–3, Theme, Reference, AudioFile | comments, themes | theme, user1–3 | Keep notes private. Report excluded media and do not open referenced paths |

## Schema boundary

Use [JSON Schema Draft 2020-12](https://json-schema.org/specification) for a future PsalmOpen JSON document. The schema declares `$schema` and `$id`. The document declares an independent format version. Define required fields, string bounds, arrays and permitted types. Keep trusted schemas local. Never select a network resource from imported data.

[uniqueItems](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.4.3) compares complete array items. Two objects can share an ID and differ in text. Rust must check per-song identities, reference resolution, nonblank content, UTF-8 byte budgets and expansion limits. The order array permits duplicates. A source adapter owns legacy syntax or XML namespace and version checks. Never validate raw VideoPsalm against a future PsalmOpen schema.

No new parser dependency, database layout or public filename is selected here.

### Unknown fields and duplicate keys

For native documents, validate the declared version against a bundled schema. Close known objects with unevaluatedProperties set to false after composition. Permit future extensions only in an explicitly defined, bounded, namespaced extension object. Preserve supported extension values on round-trip or warn and block a lossless-export claim. Reject unsupported native versions without writing.

For foreign sources, tolerate unknown fields with a counted, path-specific warning and document what is omitted. If a field affects order or identity and cannot be interpreted safely, require review. Reject duplicate JSON member names at any nesting depth before constructing a value map, including escaped equivalents and collisions created by legacy normalization. A duplicate-key failure must not trigger a permissive retry. Report the path without exposing lyric content. Duplicate source IDs across distinct objects are a separate semantic issue.

## Review evidence · revision 2

**Publication.** The [operator](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src/presentation/OperatorView.svelte#L190-L195) passes song ID and index when publishing a library preview. [IPC](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/presentation_ipc.rs#L161-L183) reads the library row again. [Preview](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/presentation.rs#L187-L205) can reuse an equal target. [Detached playback](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/presentation.rs#L422-L444) can reuse the old deck for the same song. Thus an update in place could cause either an old preview to publish new material or a new selection to reuse old material. Current conflict handling prevents that particular update path.

**Allocation.** The import title has no equivalent of the [manual title limit](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/mod.rs#L12-L31). The slide builder allocates a name and a numbered title per occurrence. A 1 MiB title multiplied by two strings and 512 slides yields 1,073,741,824 title bytes before suffixes. This is a lower bound from code inspection. No large allocation was performed.

**Editing.** The [save path](https://github.com/krzysztofrudz/psalmopen/blob/ed738def752eb92d105d85d33f9984b59b32956f/src-tauri/src/library/mod.rs#L190-L218) inserts a personal song. The immediate contract covers read-only imported rows and independent copies. Three-way comparison is conditional on future in-place editing.

**VideoPsalm.** Both external inputs carry VersionDate 20121012000000 despite differing content. The [vendor version history](https://myvideopsalm.weebly.com/history.html) describes order editing in 1.27. The [vendor discussion](https://myvideopsalm.weebly.com/blog/videopsalms-lyrics-and-chords-editor) describes multiple sequences per song. These document application features. The exact persisted syntax and default-selection behavior still need representative files.

**OpenLyrics.** Both pinned schemas accept language and transliteration variants. In 0.9 the tokens i and e are legal for lyrical and instrumental definitions. A name alone is insufficient. Version 0.8 requires a language for translation credits and excludes the arrangement role. Version 0.9 permits a translator without a language and supports arrangement credits. Preserve roles and languages in the model. On downgrade, identify the affected credit and block lossless export until resolved. Never invent a language or silently discard attribution. Offer a compatible target version when available.
