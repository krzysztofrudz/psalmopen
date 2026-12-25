# Proposal

## Why

PsalmOpen needs to prove that an operator can run a service on macOS and Windows without losing control of the audience display when a projector disconnects or an auxiliary service fails. Testing that workflow on physical hardware first will inform how the desktop application handles fullscreen projection and live session state.

## What Changes

- Add a desktop prototype with a separate operator preview and fullscreen audience output on a selected external display.
- Allow the operator to publish and navigate prepared text slides, black out the output, and restore it without relying on network access, a database, or AI.
- Keep the live slide and blackout state when the output display disconnects. Resume only on an explicit operator action, without falling back to another display.
- Verify the behavior first on Apple Silicon macOS and then on Windows using a physical external display and sample songs.
- Keep VideoPsalm import, library editing, database packaging, AI recognition, and recovery after a full application exit outside this change.

## Capabilities

### New Capabilities

- `live-projection`: Display prepared slides independently of the operator view, retain manual control during service outages, and resume output after display loss.

### Modified Capabilities

## Impact

- Introduces the first desktop projection workflow, including display discovery, window placement, and local live session control.
- Requires physical hardware checks on macOS and Windows. No existing public API or persisted data format changes.
