# Desktop verification

## Manual playback check after the architecture changes (2027-01-02)

The operator reported testing the application on a physical playback device.
No issues were reported. The device model, operating system and individual
scenarios were unspecified, so platform-specific projector checks remain open.

## Architecture review follow-up (2027-01-02)

- On Apple Silicon macOS 26.6.2, `pnpm verify` passed 139 Rust tests
  (one opt-in test ignored), 62 frontend tests, bindings, strict Svelte
  checks, Clippy and formatting. `pnpm build` produced the macOS bundle.
  Strict OpenSpec validation passed for the change and all nine items.
- Local filesystem tests checked the open staging descriptor had no links,
  replaced competing entries before backup, publication and cleanup, and
  checked both injected failure and successful publication. Read-only
  reopening verified committed WAL data, integrity and indexed and
  index-free recovery. The pinned rusqlite `serialize` feature is enabled;
  no package version, lockfile, generated type or permission changed.
- Svelte rendering tests checked English and Polish descriptions and disabled
  states for part titles and eye buttons. Deferred IPC tests covered normal
  overlapping choices, failed recovery, read-only retry and queue selection.
- Only the macOS target was installed. Linux and Windows staging code was
  neither compiled nor run here. No hardware projection was exercised.

## Cross-platform architecture (2027-01-02)

- **Software:** On Apple Silicon macOS 26.6.2 (25G83), `pnpm verify`
  passed 137 Rust tests (one opt-in test ignored), 59 frontend tests,
  binding comparison, strict Svelte checks, Clippy and formatting.
  `pnpm build` produced `PsalmOpen.app`. Strict OpenSpec validation passed
  for `prepare-cross-platform-architecture` and all nine items together.
  Regeneration left the checked-in bindings unchanged. The manifest,
  registered handlers and capability command sets agreed on 30 commands.
  Versions, tool pins, dependencies, lockfiles, capabilities, navigation
  restrictions and production CSP stayed unchanged.
- **Local runtime:** A temporary instrumented Tauri debug build embedded
  the production frontend and a WebView script that invoked the real
  commands. Each run used a fresh temporary home and database, with outbound
  IP and access to the operator profile denied by the process sandbox.
  The normal launch imported the ten bundled sample songs. A stored
  Preview loaded with virtual output closed and left Live unchanged.
  After opening the audience, direct Play of another song was confirmed at
  frame 1. Publishing Preview matched the selected text at frame 2.
  Blackout and Stop were confirmed, then closing and reopening output
  restored the stopped frame at revision 4. A separate `--virtual-audience`
  launch confirmed frame 0 without a start command. Both processes exited
  with code 0 on operator window destruction.
- **Coverage limits:** The rehearsal drove IPC programmatically. Physical
  display placement, overlapping refreshes and delivery were simulated.
  No projector, external display, Windows, Linux or mobile runtime was tested.

## VideoPsalm display and review Preview follow-up (2027-01-01)

- The operator reviewed and manually tested the completed changes, including
  inline formatting cleanup, Preview of held songs and explicit acceptance
  of the available parts. Individual manual steps were not reported separately.
- Synthetic Rust regressions cover removing known size and italic markers
  while preserving other text, and show that a held song can be previewed
  without being published or queued. Accepting the current Preview keeps the
  selected part. Play publishes that part; Plus copies all available parts as
  one queue entry. Stale or mismatched snapshots are rejected, the queue copy
  survives Preview replacement, and the original review row stays blocked
  from direct playback with byte-for-byte export.

## VideoPsalm compatibility — group 4 (2027-01-01)

### Offline comparison on the three local books

The final opt-in Rust test used the ordinary staging and confirmation paths on
three separate temporary SQLite profiles, then reopened each database for the
playback and recovery checks. All three authorized books were available and
read in place. The recycle and working books were excluded. Cargo was run
offline. The user's profile was not opened, and the temporary databases were
removed after the test. Only aggregate counts and one-based source part indices
are recorded.

| Book | Ready before → final | Review before → final | Invalid before → final | Unmapped fields before → final |
|---|---:|---:|---:|---:|
| Nowa Pieśń | 475 → 412 | 0 → 63 | 0 → 0 | 2,375 → 849 |
| Śpiewnik Pielgrzyma | 235 → 217 | 0 → 18 | 1 → 1 | 1,598 → 421 |
| Polish-English songbook | 285 → 188 | 0 → 97 | 0 → 0 | 1,372 → 579 |
| Total | 995 → 817 | 0 → 178 | 1 → 1 | 5,345 → 1,849 |

The baseline is the measurement before group 1. It ignored 859 `Sequence`
fields. The final importer resolves 681 of them and holds the remaining 178:
119 unknown or uncertain part markers, 23 missing or ambiguous references, and
36 unsupported tokens (`V102`). The other 136 ready songs have no `Sequence`.
The only invalid row has no nonblank parts. Staging and confirmation counts
agreed, with no identity collisions or additional canonical rejections.
Unmapped field occurrences fell by 3,496 (65.4%) from the baseline because of
recognized sequence fields, supported refrain tags and supported musical
metadata. These counts describe field occurrences, independently of song state.

| Book | Complete positional matches | Unique-reference orders | Representative positional trace | Source parts used for refrains |
|---|---:|---:|---|---|
| Nowa Pieśń | 334 | 2 | `1 2 3 4 5 6` | `2 4 6` |
| Śpiewnik Pielgrzyma | 213 | 0 | `1 2 3 4 5 6` | `2 4 6` |
| Polish-English songbook | 129 | 3 | `1 2 3 4 5 6 7 8` | `2 4 6 8` |

The three positional samples played each stored occurrence in its own position.
All five unique-reference orders were checked: two selected parts `1 2 3 4`
from five definitions, and three selected only part `1` from two or three
definitions. For each trace, Live matched the source marker and the expected
lyric body internally after reopening, with distinct occurrence coordinates.
Synthetic VP1 remains the evidence for repeating one stored refrain. A
representative held row per book was still blocked from playback and exported
byte for byte after reopening. Reference playback in VideoPsalm was unavailable;
these traces verify PsalmOpen against the evidenced marker rules.

### Automated, native and hardware evidence

- **Automated:** `pnpm verify` passed 118 Rust and 47 frontend tests, bindings,
  Svelte, lint and formatting. The opt-in comparison above passed separately.
  `openspec validate --all --strict` passed all nine items. Group 3's headless
  Chromium check covered both locales and confirmation paths with mocked IPC.
- **Native application:** `pnpm build` produced the Apple Silicon release
  bundle on macOS 26.6.2 (25G83). Two smoke launches of that bundle used separate
  temporary homes and a process sandbox denying outbound IP and access to the
  operator database. The operator window appeared in both; in the run with
  `--virtual-audience`, the virtual audience window also became visible. Both
  profiles initialized an empty v2 library. Interactive import through native
  WebView was not part of this smoke test.
- **Physical hardware:** No projector or external display was exercised.
  Windows, Linux and Intel macOS were not tested in this run.

Unsupported marker combinations and bilingual grouping remain review-only
when ambiguous. Style, timing, media, ZIP/VPC and transposition remain outside
the importer. Reimport does not overwrite existing songs or repair orders
imported before sequence support.

## VideoPsalm compatibility — group 3 (2027-01-01)

- The import preview and incoming-song inspection carry bounded review codes
  and original source locations. The preview page index addresses staged rows;
  source indices still include skipped rows. Review reasons remain readable
  after a kept song is reopened. Inspecting staged songs does not create or
  migrate the library.
- Rust tests cover three preview pages, unsupported values in the source,
  cancellation without writes and complete simulated Tauri callbacks for
  preview and inspection, including 128 KiB of heavily escaped text.
- The operator UI was exercised in headless Chromium against a mocked Tauri
  bridge, with the synthetic JSON example from the README in Polish and
  English. Checks covered the distinct counts, field examples, incoming and
  stored review reasons, ready-only import, keeping review records and
  cancellation. Held results offered no Play or queue action. Real persistence
  for those outcomes is covered separately by the isolated Rust tests.
- `pnpm verify` passed 118 Rust and 47 frontend tests, including the updated
  IPC bindings. `pnpm build` produced the macOS bundle. Strict OpenSpec
  validation passed all nine items. The three authorized books still yielded
  817 ready songs, 178 held, one invalid and 1,849 unmapped field occurrences.
- This was not a native WebView run or a physical projector test. Full-path
  compatibility verification remains group 4.

## VideoPsalm compatibility — group 2 (2027-01-01)

- VP1–VP2: a reopened SQLite library and rebuilt FTS index retain unused
  definitions, literal source IDs and distinct stored refrains. Preview, queue
  and Live agree on the resolved slides; both refrain occurrences have their
  own playback positions.
- VP7: cancel writes nothing; ready-only import skips the held row. Explicitly
  preserved rows remain searchable and blocked from playback after reopen, and
  export reproduces the original legacy JSON bytes. A corrected copy has its
  own identity. Reimport cannot replace the original, a corrected copy or a
  source record imported before sequence support.
- VP8–VP9: supported `Key` and `Capo` survive reopen without changing projected
  text. The importer omits over-budget values, unsupported token spellings
  and unrelated fields with bounded field warnings. Recognized refrain tags
  used as sequence markers are excluded from the unmapped-field total.
- The canonical metadata budget is checked before staging an explicit order,
  even without `Key` or `Capo`. With 5,000 synthetic definitions, 502 refrain
  references fit exactly. Orders with 503 or 512 references exceed the 64 KiB
  metadata limit; 513 exceed the reference limit. All three are held for
  review, with byte-for-byte export after reopening SQLite. The regression
  also checks literal order fields and rejects rows whose definitions alone
  exceed the metadata budget.
- `pnpm verify` passed 117 Rust and 44 frontend tests, bindings, Svelte, lint
  and formatting. `pnpm build` produced the macOS release bundle, and strict
  OpenSpec validation passed all nine items.
- In isolated in-memory imports of the same three authorized books, the ready,
  review and invalid counts matched group 1. Unmapped-field occurrences went
  from 1976 to 849 (Nowa Pieśń), 1367 to 421 (Śpiewnik Pielgrzyma), and 1143 to
  579 (Polish-English). No source material or operator database was stored or
  modified. No native GUI session, VideoPsalm reference playback or physical
  projector was tested. Operator diagnostic changes remain group 3.

## VideoPsalm compatibility — group 1 (2027-01-01)

Scope: `improve-videopsalm-compatibility` tasks 1.1–1.4 only. Existing worktree
changes were retained. No dependencies, DTOs, bindings, UI, canonical adapter,
database schema or existing library records were changed by this group.

### Read-only local evidence

The three authorized local songbooks were read from the backup's `SongBooks`
directory; the recycle folder and working songbook were excluded. All three
needed the existing legacy JSON transport repair. No source text, songbook or
database was copied into the repository. The opt-in Rust evidence test ran the
parser and existing commit path against separate fresh in-memory databases.
No application profile or operator library was opened.

Counts below are source rows before library identity conflicts. The baseline
was measured with the existing importer before adding sequence resolution.
After-change commits exactly matched the parser counts, with zero duplicates
and no additional canonical validation failures.

| Book | Ready before → after | Review before → after | Invalid before → after | Ignored Sequence before | Unresolved Sequence after |
|---|---:|---:|---:|---:|---:|
| Nowa Pieśń | 475 → 412 | 0 → 63 | 0 → 0 | 399 | 63 |
| Śpiewnik Pielgrzyma | 235 → 217 | 0 → 18 | 1 → 1 | 231 | 18 |
| Polish-English songbook | 285 → 188 | 0 → 97 | 0 → 0 | 229 | 97 |

Baseline unresolved diagnostics were zero because `Sequence` was ignored, not
because those sequences were resolved. After-change unresolved counts include
all held sequences, including unsupported tokens, not just the internal
`orderUnresolved` reason code. The invalid row has no nonblank parts.

Primary review reasons (one per held song, not mutually exclusive source traits):

| Book | Unknown/uncertain part marker | Missing/ambiguous reference | Unsupported token (`V102`) |
|---|---:|---:|---:|
| Nowa Pieśń | 30 | 9 | 24 |
| Śpiewnik Pielgrzyma | 6 | 8 | 4 |
| Polish-English songbook | 83 | 6 | 8 |

Supported explicit sequences resolved positionally in 334 / 213 / 129 songs
and by unique references in 2 / 0 / 3 songs respectively. The other ready songs
have no `Sequence`. No sequenced song had blank parts. Observed out-of-subset
cases include repeated missing IDs, tagged IDs 2 and 3, missing tagged IDs,
and an untagged ID 10. These do not justify inventing a grouping, translation
or `V102` convention; they remain review-only. No evidence contradicted the
design's conservative subset, but source playback was unavailable.

Unmapped-field occurrences decreased from 2375 / 1598 / 1372 to
1976 / 1367 / 1143 because `Sequence` is now consumed. These are field counts,
not song counts. Accurate conditional `Tag` warnings and musical metadata
mapping remain group 2.3; UI diagnostics remain group 3.

### Automated verification and limits

- `pnpm verify`: passed 110 Rust tests and 44 frontend tests, current generated
  bindings, zero Svelte errors/warnings, Clippy and formatting. One local-data
  test is opt-in and ignored by default; its explicit run passed for all three
  books.
- Eleven new synthetic regression tests cover VP1–VP6, strict and repaired
  input, exact source IDs, both equal and different stored refrains, absent
  initial IDs, unused definitions, ambiguous bilingual candidates, blank parts,
  raw numeric/null spellings and competing orders.
- Four review regressions cover unsupported `Sequence` spellings and
  `Sequences` with and without a supported order, skipping only the song
  affected by a positional song or verse array, and keeping source values out of the
  aggregate report. An extra run captured the local evidence test's output
  with synthetic private sentinels in strings and nested objects; none appeared.
  The three real books retained the same 817 ready, 178 review and one invalid
  row after these corrections.
- Exact 512 × 256-byte expansion succeeds; 513 references and 512 × 257 bytes
  require review. Instrumentation counts one retained definition, not hundreds
  of lyric copies. Input, definition text, metadata, source-slide and staging
  boundaries are checked, including the retained-original cost for held rows.
- Controlled failures at definition, marker, sequence-token and resolved-index
  reservations on the second row leave the library and FTS empty.
- Sequence resolution checks slide and materialization costs before text
  cloning. With one slide per part, 512 references, a bounded 640-byte title
  and 128 KiB text, these ceilings are dominated by the stricter reference/text
  limits; they are not independently reachable through this importer.
- `pnpm build`: produced the macOS `PsalmOpen.app` release bundle.
- `openspec validate --all --strict`: passed all nine current items.

### Remaining evidence and scope

No native GUI session, VideoPsalm reference playback, physical projector,
Windows or Linux build was exercised for this change. Persistent reopen,
FTS rebuild, Preview/queue/Live occurrence identity and operator recovery
coverage specific to these new sequences remain groups 2–4. This run does not
complete those groups. Existing source collisions still cannot overwrite or
repair pre-change imports. Only synthetic fixtures and aggregate evidence are
retained here.

## GitHub Actions

Pushes and pull requests targeting `develop` run Linux verification only.
Cargo downloads and Linux debug build outputs are cached. Release PRs to
`main` run verification and build all four packages in parallel. Each job
uses the pinned tools. Linux, Windows,
and macOS Intel build natively. The Apple Silicon package is cross-compiled
on an Intel macOS runner so packaging does not depend on Apple Silicon runner
capacity.
CI checks the executable architecture of each macOS package. The verification
job checks generated IPC contracts, tests, lint, formatting and OpenSpec.

- Linux x86-64: release binary and Debian package (`.deb`).
- Windows x86-64: NSIS installer (`.exe`).
- macOS Apple Silicon and Intel: `PsalmOpen-macos-arm64.zip` and
  `PsalmOpen-macos-x86_64.zip`. Each ZIP directly contains an ad hoc signed
  `PsalmOpen.app` and preserves its executable permissions.

Packages are available in the workflow run's **Artifacts** section for seven
days. CI does not launch a graphical session, sign Windows installers, or
notarize macOS apps.
CI wraps the macOS ZIPs in artifact archives to preserve their bytes during
extraction. The `release-<PR number>-<Git tree ID>` artifact contains all
four stable download names and `SHA256SUMS.txt`.

A push to `main` runs publication only. The merge commit must belong to a
merged release PR from this repository's `develop` branch. CI uses the
second parent to locate a successful PR run and requires the artifact name
to match both the PR number and the merged Git tree. It checks SHA-256
before upload and compares draft downloads byte for byte before publication.
Only this job has write access. If the PR build is missing or stale, the
job stops without rebuilding or publishing.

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

## Canonical song model — group 5 (2027-01-01)

Apple Silicon macOS 26.6.2 (25G83), 16 GiB RAM. `pnpm verify` passed
95 Rust and 44 frontend tests, including B1–B5, M1–M4 and P1–P6, and the
bindings, Svelte, lint and format checks. The independent local Draft
2020-12 check passed 30 structural cases and 10 raw capo cases.
`openspec validate --all --strict` passed all eight items, and `pnpm build`
produced the uninstrumented `PsalmOpen.app`.

### Native operator and IPC evidence

The measurement used a separate release build with the same presentation
commands, wire checks and Svelte UI. The test hooks seeded a synthetic queue,
scheduled a replacement as the first queue page was requested, and recorded
the largest budgeted response. Each run used a fresh temporary profile and
SQLite database, with outbound IP traffic blocked. The production package
did not include these hooks.

- In all three full runs, the native operator window imported a synthetic
  `V1 C V2 C` song and found it through search. Scripted clicks selected the
  first refrain, played the second refrain directly, and then published the
  original selection via the Preview header. The virtual audience
  acknowledged both frames, and the current marker matched the actual
  repetition. Blackout, Stop under blackout and unmasking without resuming
  were checked through the native presentation command.
- The stress workload retained a **5,000-slide / 33,554,432-byte queue**
  (including slide names and numbered titles) with backslash-heavy text.
  Active Live, its replacement and the independent Preview each used a
  5,000-slide synthetic song with a 160-scalar, 640-byte title and 24
  backslashes per slide. The operator refreshed the queue and Preview while
  replacing Live; the refreshed queue matched the count and payload size,
  Preview kept its revision, and the replacement became current. The
  refresh transferred 132 queue pages plus the Preview pages through the
  actual `WKWebView` IPC. The overlap took 391–394 ms in these runs.
- The largest response was **1,044,177 bytes** by the Rust wire estimator
  that includes the additional callback escaping. It fit under the
  1,044,480-byte payload budget, which reserves 4,096 bytes for the outer
  envelope. This value is an estimate, not a byte capture of the native
  fallback. The probe did not force Tauri's `postMessage` fallback.

### Memory evidence

`/usr/bin/time -l` supplied the native application process maximum RSS.
`ps` sampled roughly every 30–40 ms during the overlap. WebKit RSS is the
sum of the two new `WebContent` processes, the `Networking` process and the
`GPU` process. Combined values are simultaneous sampled sums, not the sum
of individual process maxima. Summed RSS can count shared pages more than
once and sampling can miss transient peaks.

| Workload | App peak RSS for the run | WebKit peak RSS sampled in workload | Combined peak RSS sampled in workload |
|---|---:|---:|---:|
| Three-slide baseline, operator and virtual audience idle | 101.6 MiB | 158.1 MiB | 259.7 MiB |
| Full queue, Preview refresh and concurrent Live replacement, three runs | 167.3–168.6 MiB | 383.0–408.0 MiB | 549.7–575.6 MiB |

These are process measurements for a synthetic, near-limit session on one
machine; the logical queue and IPC budgets do not bound WebKit or total
process RSS. The full runs kept the already-rendered operator deck in
memory while fetching its replacement pages.

### Compatibility and hardware

Only bundled and synthetic data were used; no community exports were added
to Git. The actual community VideoPsalm container/version, stable identity
conventions and encoding of multiple arrangements still need validation
with real exports. Additional formats and source replacement remain out of
scope; conflicts can be inspected but cannot overwrite an existing song.
There is no new runtime evidence for Intel macOS, Windows or Linux, for
native save dialogs or for forced IPC fallback. The virtual audience is
software evidence. No physical projector, external display routing, or
physical input device was tested for this change.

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
