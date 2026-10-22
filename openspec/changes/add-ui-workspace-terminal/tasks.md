## 1. Server

- [x] 1.1 `src/api.rs`: `GET /api/runs/:n/transcript`; `tests/ui.rs` reads two transcripts in attempt order.

## 2. Page

- [x] 2.1 `Terminal.tsx`: the transcripts on the code surface, following the end, polled while driven; `Workspace.tsx` mounts it.

## 3. Checks

- [x] 3.1 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-workspace-terminal --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.4 Verify reduced motion and keyboard access.
