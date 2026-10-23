## 1. Server

- [x] 1.1 `Cargo.toml`: `portable-pty`; `src/shell.rs`: open, attach, write, resize, close all.
- [x] 1.2 `src/ui.rs`: the shell stream; `src/api.rs`: open, input and resize routes; the exec route removed.
- [x] 1.3 `tests/ui.rs`: open, stream, resize, input, a command's output, `exit`, the exited event, input refused after.

## 2. Page

- [x] 2.1 `ui/package.json`: `@xterm/xterm` 6.0.0 and `@xterm/addon-fit` 0.11.0; `Terminal.tsx` on xterm.js with the header, the theme from the tokens, New shell after exit.

## 3. Checks

- [x] 3.1 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-worktree-shell --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.4 Verify reduced motion and keyboard access.
