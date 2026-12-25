# Proposal

## Why

Operators and developers need to rehearse audience output without a projector or second monitor. The rehearsal should use the same presentation session and rendering path as a physical audience display.

## What Changes

- Add **Virtual Audience Display** to **Audience display**, including on computers with only one physical screen.
- Open the virtual output in a separate, resizable window with a 1920 × 1080 logical canvas that preserves its aspect ratio.
- Use the existing manual projection, blackout, restore, and recognition-caption controls for the virtual output.
- Identify the simulation in the operator panel, keep audience content free of simulation labels, and allow the virtual window to close independently.
- Keep physical projection and its hardware verification separate from the simulation.

## Capabilities

### New Capabilities

- `virtual-audience-display`: Rehearse the live projection session in a resizable audience window without a physical external display.

### Modified Capabilities

## Impact

- Extends target selection, audience window lifecycle, and audience viewport layout. Reuses the existing projection state and renderer without changing Whisper or adding dependencies.
