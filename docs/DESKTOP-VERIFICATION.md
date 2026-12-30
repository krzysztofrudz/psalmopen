# Desktop verification

## GitHub Actions

The workflow runs on pushes and pull requests targeting `develop` or `main`.
Regular pull requests target `develop`; release pull requests target `main`
and go through the same checks. Jobs use the pinned tools. Linux, Windows,
and macOS Intel build natively. The Apple Silicon package is cross-compiled
on an Intel macOS runner so packaging does not depend on Apple Silicon runner
capacity.
CI checks the executable architecture of each macOS package. The Linux job
also verifies generated IPC contracts, tests, lint, formatting and OpenSpec.

- Linux x86-64: release binary and Debian package (`.deb`).
- Windows x86-64: NSIS installer (`.exe`).
- macOS Apple Silicon and Intel: `PsalmOpen-macos-arm64.zip` and
  `PsalmOpen-macos-x86_64.zip`. Each ZIP directly contains an ad hoc signed
  `PsalmOpen.app` and preserves its executable permissions.

Packages are available in the workflow run's **Artifacts** section for seven
days. CI does not launch a graphical session, sign Windows installers, or
notarize macOS apps.

## Tauri cutover (2026-12-29)

- A fresh `develop` clone on Apple Silicon macOS 26.6.2 passed frozen
  pnpm installation, locked Cargo fetch and `pnpm verify`: 25 frontend tests,
  26 Rust tests, synchronized IPC bindings, clean Svelte diagnostics, Clippy
  and rustfmt. Strict OpenSpec validation passed five current items and one
  archived change. Neither lockfile changed.
- `pnpm dev` opened the native operator window. `pnpm build` produced
  `PsalmOpen.app`, which opened the operator window from an isolated profile
  and system-only PATH with outbound IP traffic blocked. A second offline
  launch with `--virtual-audience` showed both windows, exercising the audience
  snapshot and readiness handshake. No physical projector was used.

## Direct live playback and icon actions (2026-12-30)

- Apple Silicon macOS 26.6.2: `pnpm verify` passed (32 frontend tests,
  33 Rust tests, clean Svelte diagnostics, current bindings, Clippy and
  formatting). `pnpm build` produced `PsalmOpen.app`. Both the change and
  all six current OpenSpec items passed strict validation. Existing tool
  pins, lockfiles, capabilities and projection assets were unchanged.
- The uninstrumented release started the operator and virtual audience
  windows in an isolated profile with outbound IP traffic blocked.
- In a separate hands-on trial of the release with the virtual audience, the
  operator reported that the tested behavior worked as expected. Individual
  checklist steps were not reported separately.
- An instrumented offline release rehearsal used 1170 × 732 and 800 × 572
  logical-pixel WKWebView content areas, Polish and English, and Light, Dark
  and System. It covered direct Play of duplicate-title songs, exact repeated
  slides, staged publication, queue edits, frozen drafts, blackout, Stop and
  reopening the virtual audience. Restart restored library data and theme and
  reset the session. A lost append response reconciled without a duplicate;
  a delayed preview response could not replace the newer selection.
- Scripted pointer, hover and drag events and AppKit Enter and Space exercised
  action isolation. Hit targets and action gaps met the planned minimums
  across independent 65%, 100% and 180% zoom settings. The narrow-window run
  verified tooltip dismissal on nested scrolling and anchor removal, and
  listener and tooltip cleanup on teardown.
- The test window could not render the active focus ring in the inactive
  test session, and pointer input was scripted. Manual pointer and visual
  focus verification remain open. The local run had only the built-in
  display; routed external displays, a projector, a physical trackpad and
  cable recovery were unverified. Windows, Linux and Intel macOS were not run.

## Adaptive projection text

On Apple Silicon macOS, `pnpm verify` passed (25 TypeScript tests, 26 Rust
tests, clean Svelte diagnostics, Clippy, formatting and bindings checks).
`pnpm build` produced `PsalmOpen.app`, and `openspec validate --all --strict`
passed all seven items.

An isolated native `WKWebView` rendered the production Svelte canvases at
different viewport sizes and compared logical font sizes and grapheme
rectangles. The checks covered 11 lines at 1920 × 1080 and 1200 × 900,
wrapped Polish text, an unbroken run, blank lines, and the 1 px fallback
with 1000 lines. Selecting a different inspection target kept Live
unchanged until publication; blackout and return to a short slide restored
the expected display. Rust tests exercised physical display mode and frame
token changes with simulated geometry, and retained authored boundaries
through draft preview, queueing and navigation. These checks do not cover
physical projectors, cable recovery on hardware, or the Windows webview.

On the external CX271 (2560 × 1440), a native AppKit check reproduced the
floating window below the macOS menu bar and status icons (layers 24 and 25).
The corrected window level (26) filled the display above both layers; the
identify badge (27) stayed above it. Neither test window took keyboard focus.
The existing PsalmOpen session was left running during the check. The
corrected Tauri bundle built successfully.

## Native worship workspace

An isolated offline macOS release switched between Light, Dark and System
with a draft open and a zoomed queue. The editor, preview and live canvases
kept their text, dimensions, transforms and colors. The saved layout and
draft were unchanged. The virtual audience reported one welcome frame per
launch with the original colors. System matched the current webview setting;
a simulated media query change exercised live updates. No system preference
or physical display was changed. Light persisted after relaunch when the
test allowed 1.8 seconds for WebKit storage; an immediate automated exit
had lost the last writes. Both palettes passed automated contrast checks.

An isolated offline macOS release test queued a two-slide draft, selected
its title, and used Show in preview to reopen the hidden Preview panel.
The second slide remained previewable when skipped, and Go live was disabled
in both the Preview panel and footer. After including it again, Go live in
the Preview panel published that exact slide. The virtual audience reported
only the initial welcome and the explicitly published slide.

An isolated offline macOS release test checked the hide button's minimum
32 × 32 target and Polish focus tooltip, reopened a panel at 110% zoom,
then hid all four panels and quit. On relaunch all four named buttons were
available. Restoring Live focused it; Show all panels restored the remaining
three with the earlier zoom intact. The virtual audience reported only the
initial welcome frame in each run. This test used the same display setup.

The unified editor was exercised in an isolated macOS Tauri release copy
with outbound IP traffic blocked and a temporary SQLite library. Searching
for `slady` found the lyrics of `Łagodne wybrzeże`. Opening the result,
reviewing all text and choosing a slide left the initial queue intact.
The audience webview reported exactly three text states: the initial welcome,
the second slide sent directly from an untitled draft, and a subsequently
published queue entry. Editing, saving, appending, simulated drag and drop,
and removing all entries (including the current one) caused no additional
audience text changes. This test used the virtual audience.

On Apple Silicon macOS, an instrumented release copy with outbound networking
blocked and a temporary SQLite library imported ten samples, searched lyrics,
queued a result and the mixed rehearsal, repeated a part, published, navigated,
masked and stopped the virtual audience. At 800 × 572 content pixels synthetic
pinch input produced 385, 401 and 440 pixel preview widths. Neither zoom
changed the audience text. Physical trackpad delivery remains unverified.

A second offline release run identified Built-in Retina Display and CX271 by
name, placed a badge on each and placed the projection window at (-454,-1440),
2560 × 1440 on CX271. Instrumented drag events reordered panels, entries and
parts. The selected preview survived reordering and live navigation. The
external output rendered the song, changed part, blacked out, switched to the
independent preview, and detached. This run used one external monitor. Moving
between two external targets, cable recovery, a physical projector and other
operating systems remain unverified. The macOS-only direct dependencies use
the locked Tauri bindings objc2 (MIT) and objc2-app-kit (MIT option) for
localized screen names and AppKit frame coordinates at mixed DPI.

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

## Historical foundation platform evidence (2026-12-25)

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

- Clean source snapshot without dependencies or build outputs: frozen pnpm
  install and locked Cargo fetch passed
  using local caches. `pnpm verify` took 48.33 s and the subsequent first
  `pnpm build` took 42.73 s including bundling (wall clock, one run).
  `pnpm dev` opened one native window and exited successfully. The release
  executable contained the local HTML entry and event name.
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

## Tauri presentation engine

- On Apple Silicon (macOS 26.6.2), the uninstrumented `pnpm build` produced
  and launched `PsalmOpen.app`. `pnpm verify` passed (9 frontend and 7 Rust
  tests), as did strict OpenSpec validation.
- A separate instrumented production package exercised the actual WKWebView UI
  with outbound IP traffic blocked. It verified startup with only the operator,
  explicit virtual output, wide and tall centered canvas fit, independent
  preview and publish, live navigation and shortcut guards, blackout,
  close/reopen with the latest live state (including blackout), PL/EN switching,
  and app exit when closing the operator with audience output still open.
  Audience calls to operator reads, diagnostics, mutation, window control,
  and event emission were denied. The probe did not exercise startup failure
  injection or native keyboard input from a physical keyboard.
- A separate release-mode probe used Tauri's IPC dispatcher and mock WebView
  runtime with the generated production ACL. It confirmed the operator/audience
  split and denial for an unrelated local window and a non-app origin.
- The presentation engine has no new Intel macOS, Windows, Linux X11 or
  Wayland build/runtime evidence. The earlier CI results above apply to the
  foundation only. The physical display checks for later changes are recorded
  in the native workspace section above.

## Offline song library

- On Apple Silicon (macOS 26.6.2), the release package built and started.
  `pnpm verify` passed (9 frontend and 13 Rust tests), as did strict OpenSpec
  validation. The SQLite runtime is bundled through MIT-licensed `rusqlite`
  0.44.0; this avoids depending on platform SQLite or an external server.
- An instrumented production package with outbound IP traffic blocked used a
  temporary database. It loaded the bundled sample through the operator UI,
  imported an original plain-text test file through the file-input path,
  reimported without duplicates, searched without Polish diacritics, queued
  a repeated chorus, and confirmed the actual audience changed only after
  Publish. A second application launch found the imported book while the slide
  queue returned to its initial state.
- In the same run, importing 5,000 synthetic songs took 25 ms. Across 35
  sequential search requests, the WebView-to-Rust round trip measured a
  median of 1 ms and a 95th percentile of 2 ms. This includes IPC and query
  time, excludes the UI debounce, and is not a result for a real VideoPsalm
  collection or for other platforms.
- No production VideoPsalm export was used. Compatibility beyond the
  tested plain-text patterns, real user song ordering, and the library's
  behavior on Intel macOS, Windows, and Linux are unverified.
- A follow-up macOS WKWebView run queued all ten original sample songs
  through the operator UI. The queue grew from 3 to 24 slides in click
  order, with the original preview and audience frame unchanged throughout.
  Selecting a queued slide and explicitly publishing it changed the audience.
