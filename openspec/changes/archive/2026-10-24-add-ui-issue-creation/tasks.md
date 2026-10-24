## 1. Server

- [x] 1.1 `src/gh.rs`: `create_issue`, returning the number from the URL `gh` prints; `examples/fake_gh.rs`: `issue create` that adds the issue to the store and prints its URL; `src/api.rs`: `POST /api/issues`; `tests/ui.rs` covers a title with a description, a title alone, and a blank title refused.

## 2. Page

- [x] 2.1 `Issues.tsx` and `App.tsx`: the New issue control, the composer with its keys, and `onCreate` through `act`; the composer closes only when the write worked.

## 3. Checks

- [x] 3.1 `just ui`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-issue-creation --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare the composer states listed under Fidelity, in Latte and Mocha. The `IssueComposer` story shows it empty and, once typed into, filled; `IssueComposerCreateFails` keeps the typed text after a failed create. Empty, filled and failed look alike in both themes; the error message itself is the page-level alert shared with the edit and comment actions.
- [x] 3.4 Verify keyboard access, and that a failed create keeps the typed text. The `IssueComposerCreateFails` story resolves `onCreate` false, and the issue hotkeys do nothing while composing.
