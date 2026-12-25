# Design

## Context

The root `package.json`, `pnpm-lock.yaml`, `tsconfig.json` and `src/main.ts` belong to Electron. The reference is `v0.1.0-prototype` (`a01badb`), even where older notes cite `6e6e52a`. There are no consolidated specs. The migration anticipated by `openspec/config.yaml` starts here; its database work remains separate.

`establish-live-projection` assumes Electron windows, display APIs and main-process IPC. Keep its independent preview, explicit publication, blackout and manual recovery behavior as future acceptance criteria. Leave both physical projector tasks open. `establish-virtual-audience-display` assumes the existing renderer and optional recognition captions. Preserve independent rehearsal, proportional 1920 × 1080 rendering and caption scenarios for later changes. Neither design dictates the new runtime; neither change is amended or archived here.

## Goals / Non-Goals

**Goals:** Verify one offline window, a typed request and an independent notification with a reproducible build. Keep the executable small enough to establish a performance baseline.

**Non-Goals:** Multi-window presentation, projection, storage, library, import, search, audio, recognition, localization, themes, advanced operator controls, installers for distribution, signing, notarization, releases and updates.

## Decisions

### One desktop package

Use Tauri 2 and a single Rust 2024 application crate under `src-tauri/`. Ordinary modules suffice; no Cargo or pnpm workspace. Rust owns native integration, business logic and authoritative shared state. Keep handlers thin; this read-only diagnostic needs no state store. Use Tauri's runtime; add direct Tokio, tracing or thiserror dependencies only for demonstrated needs.

Use Svelte 5 Runes, strict TypeScript and Vite in root `src/`. Render a simple dark semantic interface with native scoped CSS and local UI state. Avoid SvelteKit, UI frameworks, Tailwind and external stores. Bundle only production frontend output. No internal HTTP/WebSocket service, cloud dependency or runtime Node.js.

### Local IPC and permissions

Keep Tauri calls in `src/services/desktop.ts`. Register once before enabling requests; dispose on teardown even if registration resolves late. On failure expose a readable retry action. `get_app_info` reads package metadata and Rust target OS and architecture into `AppInfo`. Emit a payload-free `app-info-requested` notification to `main` before returning. Surface emission errors explicitly. Show command state and a received-event count separately; never infer delivery from a response or rely on arrival order.

Limit capabilities to local `main` with event listen/unlisten permissions. Explicitly scope the application command using Tauri's app command ACL or enforce caller identity in Rust; registering a command alone does not restrict it. Allow only bundled navigation in production, with a restrictive CSP permitting local assets and necessary Tauri IPC transports. Allow the local Vite origin only in development. No remote grants, shell, unrestricted files, unrelated plugins or embedded secrets.

### Rust-owned contracts

Define transport DTOs in `src-tauri/src/contracts.rs` using Serde and ts-rs with Serde compatibility. Use camelCase, explicit optional versus nullable fields, tagged enums where needed and strings for integers outside JavaScript's safe range. Export only wire types, including any structured event payload. Keep wrappers handwritten; avoid duplicate DTOs, Specta and a generic message bus.

Use an explicit Rust export entry point rather than automatic exports in ordinary tests. Generate a fresh tree in a unique temporary directory, independent of the existing bindings. `pnpm bindings:generate` replaces only the dedicated `src/types/generated/` tree after successful generation. Track `AppInfo.ts` and all generated files; never edit them manually. Use stable relative paths, sorted inventories and LF output across platforms.

`pnpm bindings:check` compares both path sets and file contents against the checked-out bindings, reports differences with a regeneration hint and cleans up temporary output on success or failure. Never regenerate in place during tests, frontend compilation or verification. Compare Serde output against the actual expected wire shape in Rust tests; type generation alone cannot prove serialization behavior.

### Reproducible development and CI

Before installation verify stable releases, peer dependencies, Node engines, Rust MSRVs, Tauri core/CLI/JS compatibility, Serde support and MIT-compatible licensing against official documentation and registries. Avoid experimental TypeScript integration. Pin exact stable Rust with rustfmt and Clippy in `rust-toolchain.toml`, supported LTS Node in `.node-version` and pnpm in `package.json#packageManager`. Track `pnpm-lock.yaml` and `src-tauri/Cargo.lock`; use frozen pnpm installs and locked Cargo operations, including desktop builds.

`pnpm dev` and `pnpm build` invoke Tauri. Its hooks call only internal Vite scripts to avoid recursion. `pnpm verify` combines `bindings:check`, `check` (svelte-check and strict TypeScript), `test` (Vitest), `test:rust`, `lint:rust` (Clippy) and `format:check` (rustfmt).

Use `.github/workflows/ci.yml` on pushes and pull requests with read-only contents access and no custom secrets. Run common checks once and compile production frontend plus native shell per target. Verify runner images before pinning labels. Prefer native runners; if Intel macOS runners are unavailable, cross-compile on Apple Silicon with the Intel target and compatible SDK. Keep each target visible even if another fails.

## Risks / Trade-offs

- macOS (`aarch64-apple-darwin`, `x86_64-apple-darwin`) → Check Xcode/SDK support and WKWebView compatibility separately. Require a production `.app` and offline smoke test on macOS; cross-compilation cannot verify Intel startup.
- Windows (`x86_64-pc-windows-msvc`) → Document MSVC build tools and WebView2 runtime provisioning on offline machines.
- Linux (`x86_64-unknown-linux-gnu`) → Document GTK/WebKitGTK 4.1 packages for Debian/Ubuntu and Fedora. Track X11 and Wayland runtime results separately.
- System WebViews vary → Match Vite output to tested engines; record JS/CSS, fonts and DPI issues. Offline operation assumes installed runtime libraries, not an offline installer.
- CI can miss runtime failures → Record configuration, compilation, packaging, startup, functional verification and hardware evidence separately. Mark missing evidence unverified; projector checks belong to later work.

## Migration Plan

1. Establish an independent prototype baseline. Move its package, lockfile, TypeScript config, `src/`, `ui/` and `tests/` together into `prototypes/electron/` during implementation. Preserve historical instructions, `docs/` and root `demos/song-recognition/`.
2. Keep `dist/main.js`, sibling preload and UI paths relative to the prototype. Verify `tests/fixtures/electron-app.cjs` still resolves the prototype root. Adjust `src/recognition.ts` from `app.getAppPath()` to `../../demos/song-recognition/live-worker.mjs` and the import in `tests/recognition.electron.cjs` to `../../../demos/song-recognition/live-transcript.mjs`. Compare all three standalone regression suites before and after the move.
3. Give Tauri independent root manifests and narrowly scoped build, test and package inputs. Verify from a clean checkout without prototype dependencies. Keep prototype tests outside standard CI and quality checks.
4. If migration fails, use a separate checkout of the unchanged tag for the original workflow. No user data conversion or history rewrite is needed.
