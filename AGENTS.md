# PsalmOpen

- Read the active OpenSpec change first. Keep edits in scope, verify before
  checking off tasks, and update English documentation alongside behavior.
- Write code, comments, documentation and commit messages in English.
- Keep shared state, business logic and native integration in Rust. Use
  small modules, explicit `Result` errors and thin Tauri commands.
- Use Svelte 5 Runes, strict TypeScript and native CSS for local UI state
  and rendering. Release subscriptions on teardown.
- Keep typed IPC in `src/services/desktop.ts`. Edit Rust DTOs, run
  `pnpm bindings:generate` and review output; never hand-edit generated files.
- Justify dependencies, verify compatibility and licenses, preserve tool
  pins and lockfiles. Keep Electron and recognition experiments isolated.
- Bundle local assets, keep permissions narrow and preserve offline use.
  Never commit secrets, private recordings, exports or user data.
- Run `pnpm verify`, `pnpm build` and `openspec validate --all --strict`.
  Report actual platform evidence separately from hardware tests.
