# Spec Delta

## ADDED Requirements

### Requirement: Resolve VideoPsalm sequence references
The VideoPsalm JSON importer SHALL treat a song's `Sequence` as explicit playback order. It SHALL preserve the source definitions and resolve every occurrence using the supported marker conventions before offering playback. Preview, Live and queue copies SHALL agree on the resolved slides.

#### Scenario: VP1 — Repeat a single refrain
- **GIVEN** an untagged first verse without an ID, an untagged verse with numeric ID 2, one refrain with numeric Tag 1 and ID 0, and an unused verse with ID 3
- **WHEN** `Sequence` is `V1 C V2 C`
- **THEN** the performance uses source parts 1, 3, 2, 3, with separate positions for both refrains
- **AND** the unused verse remains searchable and the missing ID remains absent

#### Scenario: VP2 — Refrains already appear in the source
- **GIVEN** four source parts marked V1, C, V2, C with different text for the two C parts
- **WHEN** the explicit sequence matches the complete marker list position by position
- **THEN** each source part plays exactly once in its own position, including both distinct refrains
- **AND** identical text in those positions would also retain both definitions

#### Scenario: VP3 — Existing order conventions
- **WHEN** `Sequence` is absent
- **THEN** existing `VerseOrder` and `VerseSequence` resolution and rejection rules remain in force
- **AND** a song with no order fields plays its safe definitions in source order without inserting repetitions from tags

### Requirement: Isolate uncertain VideoPsalm performances
The importer SHALL classify a safe song with an invalid, ambiguous, conflicting, unsupported or over-budget explicit order as review-only. It SHALL never silently substitute source order or another arrangement. Unsafe or unretainable rows SHALL be rejected under the existing import limits.

#### Scenario: VP4 — Missing, repeated or unknown markers
- **WHEN** `Sequence` requests C without a matching refrain, V1 has two candidates for one position, or the sequence contains the unsupported token `V102`
- **THEN** the song requires review and all safe parts remain available for inspection
- **AND** repeated markers with no complete positional match cannot be resolved by guessing a language, combining slides or comparing text

#### Scenario: VP5 — Invalid and competing fields
- **WHEN** `Sequence` is null, empty, whitespace-only, a non-string or malformed, or another explicit order disagrees with it or cannot be resolved
- **THEN** the entire song requires review even if one field alone would produce a valid performance
- **AND** equivalent supported fields resolving to the same part indices yield a single performance

#### Scenario: VP6 — Expansion limits
- **WHEN** a single 256-byte refrain is referenced 512 times
- **THEN** the performance fits the reference and expanded text limits
- **AND** 513 references or 512 repetitions of a 257-byte refrain require review before expansion

#### Scenario: VP7 — Mixed import and repeat import
- **GIVEN** one ready song, one unresolved sequence and one row with no usable text
- **WHEN** the operator inspects the batch
- **THEN** the preview reports one ready, one review and one skipped row, with the offending field and a localized reason for review
- **AND** cancellation writes nothing and importing ready songs alone skips the held row
- **AND** explicit preservation keeps the held row searchable, blocked from playback and exportable with its original sequence and tags after restart
- **AND** repeated import cannot overwrite any existing source or personal copy, including songs imported before sequence support

### Requirement: Distinguish VideoPsalm metadata warnings from playback failures
The importer SHALL preserve supported musical metadata without projecting it. It SHALL distinguish unsupported field occurrences from song counts and order failures, and SHALL report any omitted musical values without fabricating replacements.

#### Scenario: VP8 — Supported metadata
- **WHEN** a playable song supplies `Key` as `Cm` and `Capo` as the integer `1`
- **THEN** both values survive canonical storage and reload without changing the slide bodies
- **AND** consumed order, tag and musical fields do not count as unmapped

#### Scenario: VP9 — Unsupported metadata
- **WHEN** a valid performance carries `Capo` equal to `-2`, `1.0` or `1e0`, or unsupported style and timing fields
- **THEN** unsupported values are omitted with bounded field warnings and the performance remains playable
- **AND** the operator can distinguish the number of unmapped field occurrences from songs skipped or held for review
