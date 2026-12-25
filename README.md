# PsalmOpen

PsalmOpen is an offline desktop application for presenting worship songs and
readings. The Tauri migration is in progress.

The [Electron reference](prototypes/electron/README.md) runs independently.
See the [verification record](docs/DESKTOP-VERIFICATION.md) for tested behavior.

## Desktop development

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

In the main window, click **Get application information**. Check the
package name, version, OS and CPU architecture, IPC success and a separate
event count. Each successful request should add one event. Close the window
and repeat offline with the packaged application.

## IPC contracts

Edit transport DTOs in `src-tauri/src/contracts.rs` and include them in the
explicit ts-rs export. Run `pnpm bindings:generate` and review the complete
`src/types/generated/` diff alongside the Serde tests. This directory is
replaced on generation: version it, never hand-edit it or store other files
there. `pnpm bindings:check` compares a temporary export without updating it.

## License

[MIT](LICENSE). See the [prototype credits](prototypes/electron/README.md#license-and-third-party-material)
for third-party material and the terms that apply to it.
