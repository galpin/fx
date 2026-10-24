## 1. Server

- [x] 1.1 `src/api.rs`: `GET /api/runs/:n/diff` through `drive::live_worktree`, returning the diff and the most recently written file; `tests/ui.rs` covers a commit plus an uncommitted edit.

## 2. Page

- [x] 2.1 `Changes.tsx`: the file list, the hunk renderer on `parse-diff`, following the last written file; `Workspace.tsx` mounts it, shows the summary in the header, and refetches on events and while driven.

## 3. Checks

- [x] 3.1 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-workspace-changes --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.4 Verify reduced motion and keyboard access.
