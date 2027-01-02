# PsalmOpen

- Develop PsalmOpen on `develop` with Rust, Tauri 2 and Svelte 5. Target
  routine pull requests at `develop`; reserve `main` for stable releases.
  Treat `legacy/electron` as an archival reference.
- Read `openspec/STATUS.md` and the relevant change before editing.
  Verify before checking off tasks and update documentation alongside behavior.
- Write code, comments, documentation and commit messages in English.
- Follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)
  for commit messages: `type(scope): description`, with an optional scope.
- Keep shared state, business logic and native integration in Rust. Use
  small modules, explicit `Result` errors and thin Tauri commands.
- Use Svelte 5 Runes, strict TypeScript and native CSS for local UI state
  and rendering. Release subscriptions on teardown.
- Keep shared Rust logic independent of monitor, window and dialog APIs.
  The in-memory session outlives output windows. Keep data local and usable
  offline. Mobile reuse is future work; avoid speculative adapters.
- Views use typed domain modules under `src/services/`. Only `ipc.ts` imports
  Tauri core/event APIs. Services import generated types directly and never
  import views, barrels or sibling domain services. Edit Rust DTOs, run
  `pnpm bindings:generate` and review output; never hand-edit generated files.
- Justify dependencies, verify compatibility and licenses, and preserve
  tool pins and lockfiles.
- Bundle local assets, keep permissions narrow and preserve offline use.
  Never commit secrets, private recordings, exports or user data.
- Run `pnpm verify`, `pnpm build` and `openspec validate --all --strict`.
  Report actual platform evidence separately from hardware tests.
