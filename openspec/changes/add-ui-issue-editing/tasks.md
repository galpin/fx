## 1. Server

- [x] 1.1 `src/gh.rs`: `edit_title`; `examples/fake_gh.rs` takes `--title`; `src/api.rs`: `POST /api/issues/:n` and `POST /api/issues/:n/comments`; `tests/ui.rs` covers a title, a body and a comment, and a blank comment refused.

## 2. Page

- [x] 2.1 `Issues.tsx`: title and description editing with their keys, the composer; writes through `act`.

## 3. Checks

- [x] 3.1 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-issue-editing --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.4 Verify reduced motion and keyboard access.
