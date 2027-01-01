# Verification record

All bundled specimens are original synthetic data. They exercise structure only. Preserve byte encoding of vp-legacy.json when copying. The XML examples were generated for this analysis, independently of any installed OpenLP version.

## Executed probes

| Probe | Procedure | Observed result |
|---|---|---|
| VP structure | Inspect both linked OpenLP inputs with a separate compatibility reader matching the documented BOM, quoting and newline rules | One song per file. Matching identities, four definitions. No order declaration. No Rust runtime executed |
| VP transport | Normalize [legacy](fixtures/vp-legacy.json) and compare the parsed object to [strict](fixtures/vp-base.json) | Same title, IDs, Polish characters and four section texts, including the first line break |
| SQLite conflict | In empty in-memory SQLite 3.55.0, execute the repository songs DDL and INSERT with base, base again, then [edited](fixtures/vp-edited.json). Bind the same book and guid:song-01 | Insert counts 1, 0, 0. One row, original refrain retained. Query-level test only |
| OL positive | Use lxml 6.1.1 RELAX NG with the schemas linked in research.md on [0.8](fixtures/ol-0.8-order.xml) and [0.9](fixtures/ol-0.9-order.xml) | Both validate. Four definitions and four occurrences, including c twice and v3 unused |
| OL missing target | Change the final c to c2 in both positive cases. [0.8 specimen](fixtures/ol-0.8-missing.xml) | Both schemas accept the missing target. Semantic validation must flag it |
| OL repeated group | Add repeat="2" to the refrain lines in each version. [0.9 specimen](fixtures/ol-0.9-repeat.xml) | 0.8 rejects the attribute. 0.9 accepts it. This is separate from repeating c in the arrangement |

For schema replay, use a local copy of each pinned RNG file. Run from the change directory, adjusting the schema path as needed.

```sh
xmllint --noout --relaxng openlyrics-0.8.rng fixtures/ol-0.8-order.xml
xmllint --noout --relaxng openlyrics-0.8.rng fixtures/ol-0.8-missing.xml
xmllint --noout --relaxng openlyrics-0.9.rng fixtures/ol-0.9-order.xml
xmllint --noout --relaxng openlyrics-0.9.rng fixtures/ol-0.9-repeat.xml
```

All four commands should accept the XML structurally. The missing target remains a domain error. To reproduce the two other probes, change only the version attribute of the missing and repeat specimens, then select the matching schema.

## Review probes · revision 2

The 13 XML files were checked with lxml RELAX NG against the schema matching the filename. Two intentionally invalid 0.8 files are expected to fail. The other 11 are structurally valid, including the semantic counterexamples.

| Fixture suffix under fixtures/ | 0.8 | 0.9 | Interpretation |
|---|---|---|---|
| translation-no-lang.xml | Reject | Accept | Missing language cannot be inferred on downgrade |
| translation-pl.xml | Accept | Accept | Keep the translator and language |
| arrangement.xml | Reject | Accept | Preserve the arranger and warn on version loss |
| variants.xml | Accept | Accept | The same v1 occurs in multiple language or transliteration variants. Select deliberately |
| ambiguous-intro.xml | Outside probe | Accept | Both a lyrical and instrumental i exist. Require disambiguation |

The original four XML specimens remain in the package. Two additional version-swapped probes in the first table are generated in memory. An isolated Git index and checkout with core.autocrlf=true preserved the original bytes of vp-legacy.json using the fixture directory's .gitattributes. Keep hidden files when installing the folder.

## Proposed acceptance cases for subsequent changes

These cases specify expected behavior. They are not application test results.

| ID | Input or action | Acceptance condition |
|---|---|---|
| 01 | Legacy then strict in one library | One song, four sections, accents and line breaks intact. Second import unchanged |
| 02 | Strict, then edited | One source correction offered with the changed refrain visible. No write on cancel |
| 03 | Save a personal copy before 02 | Only the linked imported record is a correction candidate. Preserve the independent copy |
| 04 | [Local order convention](fixtures/psalmopen-order.json) and both matching OL files | All four definitions searchable. Preview, Queue and direct Live resolve v1 c v2 c. Accepting a correction to c affects both occurrences on the next fresh load |
| 05 | Duplicate ID with different text or unknown reference | Flag ambiguity. Preserve every section. Do not silently drop or invent occurrences |
| 06 | Identical title in two books, reused number or missing source identity | No automatic overwrite. Distinguish matching evidence from tentative suggestions |
| 07 | One invalid row among valid rows, then unreadable whole file | Identify row and reason. Only confirmed valid selections can be committed. Fatal parse error writes nothing |
| 08 | Cancel, stale preview, failed index write | No partial changes to songs, index or provenance. Stale preview requires fresh comparison |
| 09 | Reimport while another item is live or blacked out | Current audience state, queue snapshots, preview selection and draft do not change |
| 10 | File over 8 MiB, definitions over 128 KiB, sequence over 512, projection over 5,000 | Check each boundary independently, including exact limits. No unbounded expansion or silent truncation |
| 11 | Unrecognized archive, unsupported XML version, media path, external entity | Clear diagnostics. No network request, referenced file access or audience change |
| 12 | OpenLP export of the same original synthetic arrangement and reimport | Record application and XML versions. Compare IDs by meaning, text, line breaks, arrangement and credits. Explain every difference |
| 13 | Existing flat library with repeated strings | Keep current playback order. No speculative merges or claim of restored omitted sections |

## Review regression cases for subsequent changes

14. **Same song while live.** Preview occurrence 2 (c, zero-based index 1) from [the original order](fixtures/psalmopen-order.json). Start Live on another occurrence of that same revision. Accept [the reordered version](fixtures/psalmopen-reordered.json), where index 1 is v1. Live, Preview, queue, draft and blackout stay unchanged. Publish the visible old Preview and expect c. Explicitly reopen the new revision at index 1 and expect v1, even if detached Live still uses the old song ID. Repeat with no detached Live, then with blackout.
15. **Races.** Test Enter, toolbar and preview-row publication. Deliver a delayed read after a newer Preview or Stop. An expired token cannot publish. Repeating the same ID and index in a different arrangement or revision must not hit a stale cache.
16. **Bounds.** Exercise 159, 160 and 161 title scalars with one- and four-byte characters. Test a synthetic title length of 1 MiB with 512 occurrences using preflight only. Check the same path for a legacy row. Test the exact limit and one byte over for each budget in [design.md](design.md), including repeated metadata, nested repeats, unused sections and aggregate live state. Arithmetic overflow must fail before allocation.
17. **Identity.** Reorder two identical sections without source IDs. Preserve both, rebuild incoming links and never bind old links by position. Where a local link cannot be resolved, prevent automatic replacement. Changing only an order with the same VersionDate must still produce a difference.
18. **Multiple arrangements.** One set of sections has a long and a short order. Open each independently. Preserve the omitted section in search and keep two queue snapshots distinct. Missing default with multiple alternatives requires selection.
19. **Future baseline only.** Given B=A and I=L=C, accept and verify B=C without a content change. A later source revision D is source-only. Cancellation retains B=A. This test becomes applicable when imported records are editable in place.
20. **JSON policy.** Repeat a key in a nested object, then try equivalent escaped keys and a bare plus quoted duplicate. Reject before mapping without any write. Native unknown core fields fail. Unknown foreign metadata generates a warning, with review for unresolved order or identity.

## Community check when convenient

Ask how the team shares its edited songs and whether the file is a songbook or an agenda. If possible, use a disposable songbook with an invented song and a repeated chorus. Obtain two saved versions before and after a one-line edit. If the installed version allows it, save two differently named orders and change the default. Record the application version and extension. Check whether IDs persist, how order is represented and whether the text is readable. If only a container is available, mark compatibility unknown and investigate supported export choices separately. Keep private files out of the repository.

## Verification scope

This research used source inspection, data probes, SQLite and schema validation. No product build, Rust or UI test, native OpenLP or VideoPsalm session, community import, projector check or migration ran. The report makes no production compatibility claim.
