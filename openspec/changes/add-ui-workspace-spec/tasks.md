## 1. Server

- [x] 1.1 `src/api.rs`: `GET /api/runs/:n/spec` walks the proposal folder; `tests/ui.rs` reads it on the scripted change and sees the three files.

## 2. Page

- [x] 2.1 `Spec.tsx`: the document list with the tasks count, the sticky path, and the Markdown article with task checkboxes; fetched when the tab opens and on events; `Workspace.tsx` mounts it.

## 3. Checks

- [x] 3.1 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-workspace-spec --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.4 Verify reduced motion and keyboard access.
