# Tasks

## 1. Shared canvas

- [x] 1.1 Implement the exact fitting rules and verify thresholds, maxima, whitespace and sub-pixel fallback with unit tests and a native webview.
- [x] 1.2 Render and scale the result in `SlideCanvas`, verify parity at different viewport sizes, navigation and blackout.

## 2. Native and operator outputs

- [x] 2.1 Share native physical canvas geometry through typed Rust snapshots and generated bindings. Test mode changes and acknowledgement tokens, preserving explicit reassignment and virtual output.
- [x] 2.2 Pass the geometry to physical output and add per-output inspection to the operator panels. Verify output choices, independent Preview and native geometry parity.
- [x] 2.3 Remove automatic section subdivision in draft preparation and library queueing. Cover long lines, long verses, explicit section boundaries, and manual navigation in Rust tests.

## 3. Verification

- [x] 3.1 Document the behavior and report actual `pnpm verify`, `pnpm build`, and `openspec validate --all --strict` results.
- [ ] 3.2 Verify projection on physical projectors on macOS and Windows, including different aspect ratios and explicit reassignment after disconnect. Leave open without hardware.
