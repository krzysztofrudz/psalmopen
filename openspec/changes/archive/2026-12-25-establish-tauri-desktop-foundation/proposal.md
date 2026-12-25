# Proposal

## Why

PsalmOpen needs to verify offline startup, native communication and repeatable desktop builds before porting live projection. The Electron prototype provides a behavioral reference but bundles a separate browser runtime.

## What Changes

- **BREAKING**: Root development and build commands target a single-window Tauri 2 application instead of the Electron presentation prototype. Preserve the prototype separately and keep `v0.1.0-prototype` authoritative.
- Display application and system information through a Rust command and independently confirm event delivery in Svelte 5.
- Restrict native access to the local main window and bundle assets for offline use.
- Generate version-controlled TypeScript contracts from Rust and reject contract drift locally and in CI.
- Pin toolchains, lock dependencies and check builds on macOS, Windows and Linux.

## Capabilities

### New Capabilities

- `desktop-runtime`: Offline desktop startup, local IPC, restricted native access and reproducible, isolated builds.

### Modified Capabilities

## Impact

Implementation will introduce Cargo, the system WebView, a Vite frontend, GitHub Actions and new contributor instructions. Root package files and source paths currently belong to Electron. Its regression scenarios, Whisper experiments and technical notes remain available separately. This change neither ports nor supersedes the pending projection and virtual display specifications.
