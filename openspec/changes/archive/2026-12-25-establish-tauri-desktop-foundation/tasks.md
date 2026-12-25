# Tasks

## 1. Preserve the reference

- [x] 1.1 Confirm `v0.1.0-prototype` resolves to `a01badb` and record baseline results for `test:audience-display`, `test:recognition` and `test:diagnostics`.
- [x] 1.2 Isolate Electron under `prototypes/electron/` as described in the migration plan. Verify independent installation, preload, UI, fixture and demo paths and compare all three regression suites with baseline.
- [x] 1.3 Document standalone prototype commands and tag fallback. Check that the Whisper demo, historical notes and diagnostic fixtures remain available.

## 2. Establish reproducible builds

- [x] 2.1 Before installation, verify stable versions, licenses, MSRVs, engine and peer requirements, Tauri API alignment and ts-rs/Serde support against official sources. Record the selected compatible set.
- [x] 2.2 Pin Rust with rustfmt and Clippy, LTS Node and pnpm in the designated files. Check installed versions against each pin.
- [x] 2.3 Initialize one Rust 2024 crate, Tauri 2 and a root Svelte 5/Vite project with strict TypeScript. Track both lockfiles, ignore build output and verify frozen installation and locked Cargo resolution.
- [x] 2.4 Wire `pnpm dev` and `pnpm build` to separate internal Vite hooks. Verify one native window opens and production assets build without recursive hooks.
- [x] 2.5 Document per-platform dependencies, WebView prerequisites, offline assumptions and setup in README. Check instructions against the pinned tools and all four targets.

## 3. Implement native IPC and security

- [x] 3.1 Define the `AppInfo` transport DTO and prepare application metadata in Rust. Test the four values, serialized keys and string types using known inputs.
- [x] 3.2 Register `get_app_info` and emit `app-info-requested` to `main`. Verify one notification per successful request and explicit error reporting on emission failure.
- [x] 3.3 Restrict capabilities, caller access, CSP and navigation. Verify authorized IPC works while remote content, unauthorized callers, shell and unrestricted file access are denied.

## 4. Generate and verify contracts

- [x] 4.1 Enable Serde-compatible ts-rs exports only for IPC DTOs. Implement `pnpm bindings:generate`, track `src/types/generated/` and confirm two runs produce identical files matching serialization.
- [x] 4.2 Implement `pnpm bindings:check` with isolated generation. Test matching, changed, missing, unexpected and obsolete files in temporary fixtures; verify actionable failures and no checkout edits.
- [x] 4.3 Document regeneration and review rules. Confirm ordinary tests and frontend builds do not rewrite stale bindings.

## 5. Connect the interface

- [x] 5.1 Add typed wrappers in `src/services/desktop.ts` using generated types. Verify with Vitest that command success, failure and retry reach the caller correctly.
- [x] 5.2 Build a dark semantic Svelte 5 Runes interface with scoped native CSS. Verify the request button, all four fields, independent indicators and readable recovery actions.
- [x] 5.3 Test both response/event orders, missing event, subscription retry, teardown during registration and remount in Vitest. Confirm no duplicate listener or false receipt.
- [x] 5.4 Expose the documented check, test, Rust lint and formatting scripts. Run `pnpm verify` and confirm a deliberate contract mismatch fails the aggregate check in an isolated checkout.
- [x] 5.5 Update README commands and add concise English `AGENTS.md` guidance. Check coverage of Rust ownership and conventions, Runes, strict types, native CSS, generated IPC, dependencies, offline operation, privacy, OpenSpec, checks, documentation and language conventions.

## 6. Verify supported platforms

- [x] 6.1 Verify runner and SDK availability; configure `.github/workflows/ci.yml` with minimal permissions, pinned tools, platform dependencies, frozen and locked resolution. Review that common checks run once without prototype dependencies or secrets.
- [x] 6.2 Confirm CI reports successful compilation separately for `aarch64-apple-darwin` and `x86_64-apple-darwin`, identifying any cross-build.
- [x] 6.3 Confirm CI compiles `x86_64-pc-windows-msvc` with the documented Windows prerequisites.
- [x] 6.4 Confirm CI compiles `x86_64-unknown-linux-gnu` with GTK and WebKitGTK dependencies.
- [x] 6.5 Verify failed checks and builds identify the failing step or target and fail CI. Document configuration, compilation, packaging, startup, functional and hardware evidence separately per target, including unverified cases and Linux session types.

## 7. Check the integrated foundation

- [x] 7.1 Follow README from a clean checkout without prototype dependencies. Run `pnpm dev`, `pnpm verify` and `pnpm build`; inspect the production macOS `.app` for bundled local assets and absence of Electron and demo files.
- [x] 7.2 Launch the packaged macOS application offline outside the development environment. Record window interactivity, command and event results, shutdown and restart on the tested architecture.
- [x] 7.3 Record available build time, startup time, bundle size, idle RAM and CPU, and IPC latency with environment and method. Identify unavailable measurements without setting speculative thresholds.
- [x] 7.4 Review implementation evidence against the desktop-runtime scenarios and confirm `openspec validate establish-tauri-desktop-foundation --strict` and `openspec validate --all --strict` pass.
