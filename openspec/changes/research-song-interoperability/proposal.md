# Research song interoperability

## Why

A community may have edited its songbook for years. A successful import count cannot tell the operator whether those edits, unused sections and repeated refrains survived. PsalmOpen already imports plain-text VideoPsalm songbooks. Its next data model needs evidence from real inputs and an independent exchange format.

## What Changes

- Document current behavior, compare VideoPsalm with OpenLyrics and OpenSong, and record confidence and loss risks for each mapping.
- Supply original, small fixtures and explicit checks for reimport, order and validation.
- Recommend the scope of the next model change. Keep community verification separate from the laboratory results.

## Capabilities

### New Capabilities

- `song-interoperability` defines the evidence and compatibility checks required to evaluate a song format before claiming support.

### Modified Capabilities

None. The active offline library and direct playback changes keep their existing behavior.

## Impact

Research documents and synthetic fixtures only. No application edits, database migrations, dependencies, new file extensions or publication of a native standard. No private songbook is included. The fixtures are research inputs and may include deliberately non-standard syntax.

Start with [the decision record](design.md), then see [the comparison](research.md) and [the verification record](verification.md).

## Review revision 2

The highest-priority follow-up is to bound titles and slide allocation in the existing importer. Make revision-safe Preview publication a prerequisite for replacing linked songs. Keep personal copies independent. Defer three-way merging until a linked record can actually be edited. The [verification record](verification.md) separates executed experiments from proposed application regression cases.
