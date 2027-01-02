# PsalmOpen

- Develop PsalmOpen on `develop` with Rust, Tauri 2 and Svelte 5. Target
  routine pull requests at `develop`; reserve `main` for stable releases.
  Treat `legacy/electron` as an archival reference.
- Record each significant change under `Unreleased` in `CHANGELOG.md`
  alongside implementation. Include architectural milestones and explain
  their impact in plain English. Distinguish shipped work from future plans.
- Before release, reconcile the changelog with the full Git diff, commit
  history and completed OpenSpec work since the previous stable tag. Lead
  with the biggest change, even for an internal refactor. Follow
  `docs/releases/template.md` and the README. Changes to versioned notes
  on `develop` update published GitHub titles and descriptions automatically.
- Stable releases require no local `gh` login or personal access token.
  Follow README's publishing steps: push `develop` via Git over SSH and
  open the prefilled `develop` to `main` PR in the user's default browser.
  Let the user create the PR and merge with a merge commit after Desktop
  passes. GitHub Actions publishes with its own token. Verify the tag via
  `git ls-remote` and sync `main` back into `develop` after publication.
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
