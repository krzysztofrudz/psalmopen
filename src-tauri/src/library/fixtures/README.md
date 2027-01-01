# Synthetic VideoPsalm order fixtures

These fixtures contain invented text only. Strict and legacy JSON carry the
same four songs. The legacy fixture exercises unquoted member repair; existing
importer tests additionally cover literal newlines, BOM and escaped quotes.

## Local marker reference

- `Sequence` is a string of `V1`–`V9` and `C`, separated by ASCII whitespace.
- Absent `Tag` and a plain numeric `ID` from 1 through 9 supply that verse marker.
- An absent `Tag` and absent `ID` supply V1 only at source position zero.
  Further missing IDs are uncertain, not additional inferred verses.
- Plain numeric `Tag: 1` and `ID: 0` supply C.
- Nulls, quoted numbers, fractions, exponents, other combinations and `V102`
  are not equivalent spellings. Unknown or blank parts require review.
- A complete positional marker match preserves each stored occurrence, even
  for repeated markers and equal text. Otherwise every requested marker must
  have exactly one candidate. Never compare lyrics to decide identity.
- Derived markers never replace source IDs. Coexisting `VerseOrder` and
  `VerseSequence` retain their literal-ID grammars and must resolve to the same
  indices. Without `Sequence`, existing source-order and literal-ID paths remain.
- Case variants of `Sequence` and any spelling of `Sequences` require review,
  even alongside a valid order.
- Song rows and verses must be JSON objects. A non-object song row or verse
  invalidates only the affected song.

Expected zero-based orders: the first song resolves to `[0, 2, 1, 2]`, retaining
the unused fourth definition and absent initial ID; the second resolves to
`[0, 1, 2, 3]`, retaining both refrains. The third preserves exact string,
exponent and large numeric IDs. The fourth remains source ordered.

Before sequence support, the first song had no explicit resolved order and
played `[0, 1, 2, 3]`. The regression characterizes that old path by removing the
formerly ignored field, without retaining an unsafe alternate parser.

Tests in `../tests_videopsalm.rs` cover VP1–VP6, competing fields, raw marker
spelling, budgets and controlled allocation failures. The opt-in local evidence
test reads only the three authorized books selected by
`PSALMOPEN_VIDEOPSALM_BOOKS`, excluding the recycle and working books. It uses
fresh temporary SQLite profiles, reopens them to verify stored occurrences, and
prints only aggregate counts, fixed categories and one-based part indices.
Unsupported values, nested content and lyrics are never printed.
No source book, exported record or private database belongs in this directory.
