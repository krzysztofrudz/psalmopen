# Desktop verification

## Electron reference

macOS arm64, Node 26.14.0, pnpm 10.33.0, Electron 45.6.1.
Before relocation (`v0.1.0-prototype`, `a01badb`), frozen installation and
TypeScript compilation succeeded. Parallel first launch raced while extracting
Electron. Running the suites sequentially passed all 11 scenarios:
`test:audience-display` (4), `test:recognition` (6, including a simulated
worker failure) and `test:diagnostics` (1). Displays and microphone input
were simulated; this does not verify physical projection or model quality.

After relocation, a separate frozen install in `prototypes/electron/` and
the same sequential runs passed 4 + 6 + 1 scenarios (all exit codes zero).
Chromium logged `TASK_SUPPRESSION_POLICY: (os/kern) invalid argument (4)`
during the display suite. No scenario failed. The demo worker path was
checked on disk, not tested with a live model.

## Foundation dependency selection (2026-12-25)

Pre-install compatibility review of direct dependencies, not a build result.
Sources: [Rust stable manifest](https://static.rust-lang.org/dist/channel-rust-stable.toml),
[Node releases](https://nodejs.org/dist/index.json), [npm](https://registry.npmjs.org/),
[crates.io](https://crates.io/), [Tauri version policy](https://v2.tauri.app/develop/updating-dependencies/)
and [ts-rs documentation](https://docs.rs/ts-rs/12.0.1/ts_rs/).

- Rust 1.101.0 stable supports edition 2024 and exceeds the declared Rust
  minimums: tauri 2.13.1 and tauri-build 2.8.1 (1.92), serde 1.0.230 and
  serde_json 1.0.157 (1.71), ts-rs 12.0.1 (1.78). Tauri requires
  tauri-build ^2.8.1 and serde ^1. Keep ts-rs `serde-compat` enabled.
- Tauri CLI 2.13.1 and JS API 2.13.0 match the native 2.13 minor.
- Node 26.14.0 LTS satisfies pnpm 10.33.0 and all selected Node engines,
  including Vitest 5.1.2 (Node 26+, Vite 8 supported). Use @types/node
  26.6.12 for tooling. @sveltejs/vite-plugin-svelte 7.4.0 accepts Vite
  8.4.6 and Svelte 5.63.0 (^5.46.4). svelte-check 4.8.2 accepts Svelte 5
  and TypeScript 6.0.3 without requiring the TypeScript 7 transition.
- Tauri and Serde packages offer MIT or Apache-2.0. TypeScript is
  Apache-2.0; remaining listed npm packages and ts-rs are MIT. Preserve
  upstream license notices; these licenses allow use in the MIT project.

## Platform evidence (2026-12-25)

The [runner inventory](https://github.com/actions/runner-images) lists the
four selected native images. Both macOS images list Xcode 26.6, Windows
lists the Windows 11 SDK, and Ubuntu lists GNU C++ compilers. Workflow YAML,
action tags and inputs were reviewed locally.

[Desktop run 51821366527](https://github.com/krzysztofrudz/psalmopen/actions/runs/51821366527)
at `980a118` passed the host-target check and release compilation on all
four native runners. No cross-compilation was used. Ubuntu also passed
`pnpm verify`; the other jobs omit that shared step by design. CI used
`--no-bundle` and did not launch the application.

[Negative test 51823145966](https://github.com/krzysztofrudz/psalmopen/actions/runs/51823145966)
used an isolated commit (`aa03034`) with a stale TypeScript binding and a
Windows-only Rust `compile_error!`. The workflow failed as expected. Linux
reported failure in “Check contracts, frontend, Rust, lint and formatting”
and skipped compilation. Windows failed in “Compile desktop application”.
With `fail-fast: false`, Intel macOS completed successfully. GitHub cancelled
the Apple Silicon job before any steps ran because no hosted runner was
available after 15 minutes ([annotations](https://api.github.com/repos/krzysztofrudz/psalmopen/check-runs/160214536725/annotations)).
The negative test therefore provides no ARM64 compilation result. Neither
injected fault is part of the migration branch.

| Target / runner | Configuration | Compilation | Package | Startup | Functional checks | Projector |
| --- | --- | --- | --- | --- | --- | --- |
| Apple Silicon / macos-26 | Reviewed | Local and CI pass | Local .app | Local pass | Manual offline pass and instrumented release | Untested |
| Intel / macos-26-intel | Reviewed | CI pass | Untested | Untested | Untested | Untested |
| Windows x64 / windows-2025 | Reviewed | CI pass | Untested | Untested | Untested | Untested |
| Linux x64 / ubuntu-24.04 | Reviewed | CI pass | Untested | Untested | X11 and Wayland untested | Untested |

### Apple Silicon baseline

- Clean source snapshot with no `prototypes/`, `demos/`, `node_modules/`
  or target directory: frozen pnpm install and locked Cargo fetch passed
  using local caches. `pnpm verify` took 48.33 s and the subsequent first
  `pnpm build` took 42.73 s including bundling (wall clock, one run).
  `pnpm dev` opened one native window and exited successfully. The release
  executable contained the local HTML entry and event name, with no Electron
  framework, Whisper or demo worker in the package.
- Local Command Line Tools, macOS SDK 15.5, pinned Rust and JS tools.
  `pnpm verify`: 4 Rust tests, 5 Vitest cases, clean Svelte diagnostics,
  Clippy, rustfmt and generated bindings. Two exports were byte-identical.
  Temporary fixtures confirmed drift detection for edited, absent, extra
  and obsolete files. A stale type failed aggregate verification without
  being overwritten. A first fixture symlinked the HTML entry outside the
  Vite root; copying the entry into the fixture corrected the test setup.
- Tauri reported a 10.52 MiB `.app`. Package contents: executable, icon
  and Info.plist. `otool -L` listed system libraries including WebKit.
- Two launches from `/` with a system-only PATH and outbound IP traffic
  denied by a process sandbox: 662 ms and 194 ms to the first visible
  window (CoreGraphics sampling at approximately 10 ms, including launch
  overhead, not time to interactivity). One window each. Both exited 0
  after normal termination. After three seconds, `ps` reported 98,048
  and 99,440 KiB RSS and 0.0% and 1.1% CPU for the main process only.
  WebKit helpers are excluded. These snapshots are not steady-state limits.
- A separate release build with temporary test instrumentation, under the
  same outbound IP restriction, clicked the real button in WKWebView.
  It displayed PsalmOpen, 0.1.0, macos, aarch64, success and one event.
  The ACL denied shell execution, file reads and frontend event emission.
  The generated capability grants only local `main` access. Navigation
  rejection was unit-tested, not tested with an external site.
- Twenty subsequent sequential `get_app_info` calls measured in the
  instrumented WebView via `performance.now()` had a median of 1 ms
  (0–3 ms; zeros reflect timer precision). The probe closed the window
  after reporting.
- Manual offline check of the uninstrumented `PsalmOpen.app`: with outbound
  IP traffic blocked for the process, the user confirmed that the button
  displayed PsalmOpen 0.1.0, macos, aarch64 and IPC success. The event count
  advanced from 1 to 2 on the second request. Closing the window exited
  the process successfully. No system network settings were changed.

### Review follow-up

- On Apple Silicon (macOS 26.6.2, SDK 15.5), `pnpm build` produced a `.app`
  with `LSMinimumSystemVersion` and Mach-O `minos` both set to 14.0.
  The packaged binary opened one visible window from `/` with outbound IP
  traffic denied; this launch check did not exercise the UI.
  macOS 14.0 is the deployment minimum, not a runtime test result.
- A local release-mode probe used Tauri's mock WebView runtime, the generated
  production ACL and the real Rust IPC dispatcher. The local `main` window
  could invoke `get_app_info`, subscribe to `app-info-requested` and
  unsubscribe. Both `get_app_info` and event subscription returned explicit
  ACL denials for a different local window and for a non-app origin presented
  as `main`. The probe required no network connection or production
  permission changes.
- The probe verifies backend authorization, not the native WebView transport
  from a remote page. Remote navigation and CSP were not retested in a real
  WebView, and no new runtime tests were run on Intel macOS, Windows or Linux.
