## 1. Server

- [x] 1.1 `src/api.rs`: `POST /api/runs/:n/exec` and `worktree` on each run; `tests/ui.rs` runs a command with output on both streams and a failing exit.

## 2. Page

- [x] 2.1 `Terminal.tsx`: the header, scrollback, prompt line and keys; `Workspace.tsx` mounts it.

## 3. Checks

- [x] 3.1 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-workspace-terminal --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.4 Verify reduced motion and keyboard access.
