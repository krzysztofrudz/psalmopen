# OpenSpec status

`develop` tracks the Tauri application. The earlier Electron specifications
and their verification notes are preserved on `legacy/electron`.

## Active Tauri changes

- [Presentation engine](changes/establish-tauri-presentation-engine/tasks.md):
  remaining IPC lifecycle checks and native platform verification.
- [Worship workspace](changes/redesign-worship-workspace/tasks.md):
  remaining physical input, layout and display-routing checks.
- [Adaptive projection text](changes/adaptive-projection-font-size/tasks.md):
  physical projector checks remain open on macOS and Windows.
- [Offline song library](changes/establish-offline-song-library/tasks.md):
  implementation tasks complete; awaiting spec consolidation and archive.
- [Direct live playback and icon actions](changes/direct-live-playback-and-icon-actions/tasks.md):
  direct publication, shared preview and accessible row actions for the Tauri operator.

## Consolidated specifications

The [archived cross-platform architecture change](changes/archive/2027-01-02-prepare-cross-platform-architecture/tasks.md)
extended both specifications with Preview, output delivery and recovery guarantees.

- [Canonical song model](specs/canonical-song-model/spec.md), established by
  the [archived song model change](changes/archive/2027-01-01-establish-canonical-song-model/tasks.md)
  and extended by the [archived VideoPsalm compatibility change](changes/archive/2027-01-01-improve-videopsalm-compatibility/tasks.md).
- [Desktop runtime](specs/desktop-runtime/spec.md), established by the
  [archived foundation change](changes/archive/2026-12-25-establish-tauri-desktop-foundation/tasks.md).

See the [desktop verification record](../docs/DESKTOP-VERIFICATION.md) for
software, native runtime and hardware evidence.
