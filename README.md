# PsalmOpen

[![Latest release](https://img.shields.io/github/v/release/krzysztofrudz/psalmopen?label=latest%20release)](https://github.com/krzysztofrudz/psalmopen/releases/latest)

PsalmOpen is an offline desktop application for presenting worship songs and
readings. It uses Rust and Tauri 2 for the native application, Svelte 5 for
the interface, and a local SQLite song library.

## Download

Choose a package from the [latest stable release](https://github.com/krzysztofrudz/psalmopen/releases/latest).

| Platform | Download | Requirements |
| --- | --- | --- |
| macOS · Apple Silicon | [App ZIP](https://github.com/krzysztofrudz/psalmopen/releases/latest/download/PsalmOpen-macos-arm64.zip) | macOS 14 or later |
| macOS · Intel | [App ZIP](https://github.com/krzysztofrudz/psalmopen/releases/latest/download/PsalmOpen-macos-x86_64.zip) | macOS 14 or later |
| Windows · x64 | [Setup EXE](https://github.com/krzysztofrudz/psalmopen/releases/latest/download/PsalmOpen-windows-x64-setup.exe) | WebView2 Runtime |
| Linux · x64 | [Debian package](https://github.com/krzysztofrudz/psalmopen/releases/latest/download/PsalmOpen-linux-amd64.deb) | Debian-compatible system with GTK 3 and WebKitGTK 4.1 |

Compare your download's SHA-256 hash with [SHA256SUMS.txt](https://github.com/krzysztofrudz/psalmopen/releases/latest/download/SHA256SUMS.txt).
On macOS, extract the ZIP and move `PsalmOpen.app` to Applications. On
Windows, run the setup EXE. On Linux, install the downloaded `.deb` with
your package manager (for example, `sudo apt install ./PsalmOpen-linux-amd64.deb`
from the download directory).

The macOS apps are ad hoc signed and have no Apple notarization. The Windows
installer has no publisher signature. Your operating system may ask you to
confirm the source. Install the system runtime before going offline.

When upgrading from 0.1.0, quit PsalmOpen and back up its application data
directory before opening the new version. The local library upgrades to a
new database schema on first access. Keep the pre-upgrade backup if you
need to return to 0.1.0. Existing imports retain their stored playback order;
reimporting the same records does not repair it.

To try PsalmOpen on one screen, open the app and click **Start** to open the
Virtual Audience Display. Use the Play icon on a queue entry or slide to
send it directly to that window. See [Rehearse a presentation](#rehearse-a-presentation)
for the controls and song library.

## Desktop development

`develop` is the default branch and the target for regular pull requests.
Promote verified changes from `develop` to `main` through a release pull
request. `main` is reserved for stable releases. The archived Electron
application and experiment notes are on `legacy/electron` at
`v0.1.0-prototype`.

### Writing release notes

Record significant changes in [Unreleased](CHANGELOG.md#unreleased) as
you implement them. Include architecture, user workflows, fixes and
migration risks. Before release, fetch the tags and review `git log`,
`git diff` and completed OpenSpec changes since the previous stable tag.
Check the full diff even when the commit titles only mention packaging.

Copy [the template](docs/releases/template.md) to `docs/releases/vX.Y.Z.md`.
The first line becomes the GitHub title. Keep a blank line after it.
Lead with the most important change and explain why it matters in plain
English. Separate current capabilities from future plans. Omit unused
sections. Keep Highlights, Downloads & Installation and Full Changelog.
Verify packages, signing, migration instructions and hardware claims.

Move the Unreleased bullets under `## [vX.Y.Z — Title](docs/releases/vX.Y.Z.md)`
in [the changelog](CHANGELOG.md), newest first, leaving `## Unreleased`
empty. Use the same title as the notes. `pnpm release:check` validates
the history as part of `pnpm verify`. Release PRs also require an empty
Unreleased section. Review the rendered notes before merging.

### Correcting published releases

Treat versioned notes on `develop` as public. Pushing a change to
`docs/releases/v*.md` runs [Sync release notes](https://github.com/krzysztofrudz/psalmopen/actions/workflows/release-notes.yml).
It validates all notes and reconciles titles and bodies for existing stable
releases using the workflow token. Direct edits on GitHub will be overwritten.
Drafts, prereleases, tags and packages stay untouched. To retry, run the
workflow manually on `develop`. Check the public release page afterwards.

### Publishing a stable release

Update the version in `package.json`, `src-tauri/Cargo.toml` and the Cargo
lockfile on `develop`, prepare the notes above and run
`node scripts/release-notes.mjs --candidate`.
[Open a release PR](https://github.com/krzysztofrudz/psalmopen/compare/main...develop?quick_pull=1)
and wait for **Desktop** to finish successfully. Use **Create a merge
commit** within seven days of the build. GitHub Actions publishes the four
packages from that PR only if the merged files exactly match the tested
files. Squash merges, rebases, expired artifacts and existing tags block
publication. If the packages expire before merging, rerun the PR workflow.
GitHub verifies the draft downloads before publishing the version tag and
latest release using the workflow token. If verification fails
after draft creation, inspect and remove the unpublished draft before
rerunning the failed job. Merge `main` back into `develop` after release.

Use Node 26.14.0 LTS (`.node-version`), pnpm 10.33.0 (`packageManager`) and
rustup with Cargo on PATH. From the repository root, rustup selects Rust
1.101.0, rustfmt and Clippy via `rust-toolchain.toml`. If rustup was installed
without changing PATH, run `. "$HOME/.cargo/env"` in the current Unix shell.

Install the [Tauri desktop prerequisites](https://v2.tauri.app/start/prerequisites/)
for the host before building:

| Target | Build environment | System runtime |
| --- | --- | --- |
| `aarch64-apple-darwin` | Apple Silicon, Xcode Command Line Tools with macOS SDK | WKWebView on macOS 14.0 or later |
| `x86_64-apple-darwin` | Intel Mac with the same tools, or an SDK supporting cross-compilation | WKWebView on macOS 14.0 or later |
| `x86_64-pc-windows-msvc` | Visual Studio C++ desktop workload, Windows SDK and MSVC Rust | WebView2 |
| `x86_64-unknown-linux-gnu` | GNU C/C++ toolchain, pkg-config and development libraries below | GTK 3 and WebKitGTK 4.1 |

macOS 14.0 is the deployment minimum: its system WebKit exceeds the
frontend's Safari 16.4 build target. Runtime results are limited to the
versions and architectures listed in the [verification record](docs/DESKTOP-VERIFICATION.md).

On Debian/Ubuntu install `build-essential pkg-config libwebkit2gtk-4.1-dev
libssl-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev curl wget file`.
On Fedora use the C development tools plus `gcc-c++ pkgconf-pkg-config
webkit2gtk4.1-devel openssl-devel libxdo-devel libappindicator-gtk3-devel
librsvg2-devel curl wget file`.

```sh
pnpm install --frozen-lockfile
cargo fetch --locked --manifest-path src-tauri/Cargo.toml
pnpm dev
```

Close the app before running `pnpm build` for a native production build.
Tauri runs `web:dev` (loopback only) or `web:build` internally. Artifacts
are in `src-tauri/target/release/`, with bundles under `bundle/`.
Provision the system WebView before going offline. The installed app uses
local assets and needs no Node, Cargo or development server. Test rendering,
fonts and scaling on each target, including both Wayland and X11 on Linux.

## Project layout

- `src-tauri/` — Rust application, native windows, SQLite, and IPC permissions.
- `src/` — Svelte 5 operator and audience views, local UI state and typed services.
- `src/services/` — application diagnostics, library, presentation, projection
  and display routing, each using the shared `ipc.ts` transport.
- `openspec/` — [current specifications and open work](openspec/STATUS.md).

## Quality checks

Run `pnpm verify` for the following checks, or invoke them individually:

| Command | Purpose |
| --- | --- |
| `pnpm bindings:check` | Verify generated IPC files |
| `pnpm check` | Svelte and strict TypeScript diagnostics |
| `pnpm test` | Vitest frontend tests |
| `pnpm test:rust` | Locked Cargo tests |
| `pnpm lint:rust` | Clippy for all crate targets, treating warnings as errors |
| `pnpm format:check` | Check Rust formatting |

Run `openspec validate --all --strict` with OpenSpec 2.3.0. GitHub Actions
runs the shared checks on Linux x86-64 and builds packages for all four desktop
targets. Open a successful [Desktop workflow run](https://github.com/krzysztofrudz/psalmopen/actions/workflows/ci.yml)
on GitHub and download the artifact for your target: Linux `.deb`, Windows
`.exe` installer, or macOS `.app` ZIP for Apple Silicon or Intel. See the
[CI and platform verification record](docs/DESKTOP-VERIFICATION.md) for runtime
coverage.

In the main window, expand **Application diagnostics** and click
**Get application information**. Check the
package name, version, OS and CPU architecture, IPC success and a separate
event count. Each successful request should add one event. Close the window
and repeat offline with the packaged application.

## Rehearse a presentation

Use **Theme** in the top bar to switch instantly between **Dark** (default),
**Light** and **System**. System follows changes to the operating system's
appearance. The operator remembers this choice locally, independently of
the panel layout. Slide previews, live output and the audience window keep
their original colors in every mode.

The operator window starts with a bundled sample deck. Select a slide to
preview it, then use Play in the Preview panel or footer to publish it to the
live monitor and any assigned audience output. The Play icon on a row sends
that row directly and keeps your preview in place. **Previous live** and **Next live** change the
live slide without changing your preview. **Black out** masks the live
output; **Restore output** shows the current live slide.

Click **Start** to open the resizable **Virtual Audience Display**. It fits
the complete 1920 × 1080 canvas within the window, using black padding as
needed. Click **Detach** or close that window to end output. Starting again
restores the latest live slide and blackout for the running session.
Closing the operator window ends the session; relaunching resets the deck
to its initial state.

The standard slide font stays in use for up to 11 lines after wrapping
when the entire text fits. Longer slides, and shorter slides that overflow,
use the largest smaller size that fits without scrolling. Physical screens
use their own display geometry; without an assigned screen, the operator
views use the 1920 × 1080 reference. When you have multiple outputs,
use the display selector in **Preview** or **Live output** to inspect a
specific layout without changing routing or publishing a slide.

With the operator window focused, use ←/→ for live navigation, Enter to
publish the preview and B to toggle blackout. These shortcuts do not
override keys consumed by a focused control. Use **Polski / English**
to change the interface language; the sample slides remain in Polish.

The footer and live panel identify the current source and part and report
delivery for each live target. **Waiting** means no current receipt;
**Partial delivery** means some targets have received it. **Live** means
all live targets acknowledged the current unmasked frame. **No output**
means the frame is current locally. **Bring audience forward** raises the
virtual window.
**Stop** clears playback to black while retaining the preview and open outputs.
Use any Play action to resume. Turning blackout off alone does not resume playback.

The packaged application runs offline. The screen strip shows detected monitors. Click
**Identify displays** or a monitor name to show numbered badges for five
seconds. Keep the operator display free. On an independent screen select
**Live output** or **Preview**, or drag the matching source from the strip.
On macOS, the routed output covers the target screen's menu bar, including
during blackout, while the operator screen keeps its menu bar.
Drag **Move** to a different free external monitor or use **Detach**.
The map checks for display changes; reassign disconnected displays explicitly.
**Received** indicates that the output webview acknowledged the frame.
It cannot establish that a projector is powered on.

Pinch on a panel to scale it, or use the space between panels or the
workspace slider for global scale. The green outline shows the target.
Hardware gesture delivery still needs a manual check. Use +/− or click the
percentage to reset a panel. Drag a header to reorder, resize from the
lower right, or focus the resize handle and press left/right. Hover over
an icon or focus it with Tab to see its action. **×** hides the panel.
Click its name under **Hidden panels** to bring it into view. When two or
more panels are hidden, **Show all panels** restores them together, keeping
their order, widths and zoom. This also works after restarting with all
panels hidden. **Reset layout** restores the default layout instead.

**Load rehearsal** appends songs, a welcome text and a reading. Click a title
or Eye to open Preview without changing the live frame. Play on an entry
starts its first included slide; Play on a part presents that exact occurrence.
If a part is skipped, include it before publishing. The loop arrow repeats a
part and the slash or check mark skips or includes it. Drag only from the
Grip, use Up/Down while it has focus, or click the arrow buttons to reorder.
Tab to any icon and use Enter or Space to activate it; focus and hover show
the action and any reason it is disabled.

Trash removes a whole entry without a confirmation. Removing the live entry keeps its
current frame, including blackout, until an explicit presentation action.
Previous/next are disabled for that detached frame. The queue may be empty.

### Use the offline song library

Click a song title or Eye to preview its stored parts. Play starts at the
first part straight from search, without queueing or changing the preview.
Use Play on a part in Preview to begin there instead. Previous and Next
stay within that stored song.

Use Pencil to edit a copy or **New text** to start a draft. Imported
songs open with a blank line between verses. Blank lines add space, including
consecutive blank lines. Enable **Start a new slide at each blank line** to
split the draft into verses instead. Type `---` on its own line to mark an
explicit part boundary. Personal library copies retain their saved part
boundaries, shown as `---` in the editor and omitted from projection.
Leave the title empty to use the first nonempty line (up to 64 characters).
**Scripture** includes a supplied reference on each slide. **Full text** shows
the entire draft. Use the slide picker below the editor to inspect the
authored parts. Long parts stay on one slide and the projected font adjusts
to fit.

- **Save** creates a personal library copy using the same part boundaries
  as the editor. Existing titles are protected; choose a different title to
  save a variation.
- Plus appends the draft without saving or publishing.
- Play in the editor presents the chosen slide directly without
  saving or adding an entry. Previous/next now navigate that frozen draft.
  Further typing, searching and queue edits leave it unchanged. Preview and
  footer Play publish whichever stored or queued part is staged in Preview.

In the operator panel, click **Load sample** to add ten original test
songs, or **Import .json** to select a plain-text UTF-8 VideoPsalm songbook
up to 8 MiB from your own files. Some legacy exports with unquoted keys
and literal line breaks are supported. Compressed `.vpc`, agendas, Bible
files and media are outside this importer.

Search by title, song number or lyrics; Polish diacritics are optional.
Use Plus to append the stored parts without changing the preview or live
output. To queue the continuous text, use Pencil and then Plus in the editor.
Eye next to the append notice previews the added entry. Repeated parts are
preserved when the export identifies their order. A song with an unresolved
explicit order is held for review. Import only the ready songs or also
retain the held originals. Click a retained song to preview its available
parts in file order. **Use available parts** above the slide or in the
footer confirms just this preview, keeping the selected part.
Press Plus above the slide or beside the library
song to queue all confirmed parts as one entry. Press Play separately to go
live. The queue copy stays available after replacing the preview, which
discards the confirmation. The original remains blocked from direct Play
and queueing. **Details** offers original export and a separate personal
copy with an explicitly chosen order.

Inspection, Preview, Live, queue and editor reads hide VideoPsalm size tags
(`<s846>`, `</s>`) and italic tags (`<i>`, `</i>`). This also applies to
presentation and editor reads of migrated legacy songs. Stored originals and
personal text are unchanged.

For ready songs, the importer preserves a nonblank `Key` of up to 32 Unicode
characters and a plain JSON integer `Capo` from −1 through 24 when the values
fit the metadata budgets. These values do not change playback or appear on the
audience display. Unsupported forms such as `Capo: -2`, `1.0`, `1e0` or `"1"`
are omitted with an unmapped-field warning. Styles, timings and tags outside
the supported sequence convention are not imported as presentation settings.

For example, save this synthetic book as a `.json` file:

```json
{
  "Text": "Import example",
  "Songs": [
    {"Text":"Ready with music","Sequence":"C C","Key":"Cm","Capo":1,
     "Verses":[{"ID":0,"Tag":1,"Text":"Synthetic refrain"}]},
    {"Text":"Ready with warnings","Key":"G","Capo":-2,"Style":"example",
     "Verses":[{"Text":"Synthetic line","Duration":2}]},
    {"Text":"Needs review","Sequence":"V1 C","Verses":[{"Text":"Synthetic opening"}]},
    {"Text":"Skipped","Verses":[{"Text":" "}]}
  ]
}
```

The preview shows **2 ready songs, 1 requiring review, 1 invalid song skipped
and 3 unmapped source field occurrences** (`Capo`, `Style` and `Duration`).
Field locations use zero-based source array indices: `Songs[2].Sequence` is
the third song's order, which requests a missing refrain. The warnings on the
second song do not block playback. On an empty library, **Import playable
songs** adds two songs and leaves the held song out; **Import and keep review
records** also retains its original for inspection and recovery. **Cancel**
adds nothing.

The SQLite library lives in PsalmOpen's application data directory and
survives restart. Reimporting the same source records cannot overwrite them
or repair the order of songs imported before sequence support. The slide
queue remains in memory and resets when you quit. No external songbooks are
bundled or downloaded.

## IPC contracts

Rust owns the offline SQLite library, queue, Preview and Live state. Closing
an output leaves the in-memory session running. Keep Tauri commands thin:
desktop code handles monitors, windows and save dialogs; session decisions,
frame calculations and data generation use ordinary Rust values. Mobile
reuse is future work. Add platform adapters only for current integrations.

Views call `application.ts` for diagnostics, `library.ts` for local data,
`presentation.ts` for actions and paged queue, Preview and draft results,
`projection.ts` for output and receipts, and `displays.ts` for screen routing.
Only `ipc.ts` imports Tauri core and event APIs. Services import generated
types directly and do not depend on other domains or components. Views own
subscription lifetimes. `src/main.ts` selects a view by window label.

For backups and original exports, choose a fresh local name. Saves keep
the work file open and publish without replacement. macOS requires
cloning on the same volume as the system temporary file (typically APFS).
Linux requires anonymous files, `/proc/self/fd` and hard links. Windows
uses an exclusive file and a handle-based rename. Unsupported operations
fail without falling back to overwriting or copying into the selected path.

Backup checks for SQLite sidecars before staging and publication. These
checks cannot prevent creation of a sibling after the final check. SQLite
builds the backup in private memory before writing it to the retained file.
Available memory and SQLite's 1 GiB memory database limit constrain the
size of backups. Original exports still stream incrementally.

Edit transport DTOs in `src-tauri/src/contracts.rs` and include them in the
explicit ts-rs export. Run `pnpm bindings:generate` and review the complete
`src/types/generated/` diff alongside the Serde tests. This directory is
replaced on generation: version it, never hand-edit it or store other files
there. `pnpm bindings:check` compares a temporary export without updating it.

## License

[MIT](LICENSE).
