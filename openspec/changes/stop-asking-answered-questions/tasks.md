## 1. Server

- [ ] 1.1 In `src/issues.rs`, extract the stale comparison from `standing` into a function that tells whether the latest `Triaged` basis differs from `triage::basis(issue)`; `standing` calls it.
- [ ] 1.2 In `src/api.rs` `list`, return `latest_questions(history)` only when the issue is in needs info and the verdict is not stale.
- [ ] 1.3 In `tests/ui.rs`, extend the needs-info test: after the answers POST adds the comment to the fake `gh`, the list returns no questions for #12.

## 2. Page

- [ ] 2.1 Check that `act` reloads the issue list after a POST, so the form unmounts after a submit; add the reload if it does not. Add a test if code changed.

## 3. Finish

- [ ] 3.1 Add a Fixed line to `CHANGELOG.md` ending `(#137)`.
- [ ] 3.2 `cargo test`, `cargo clippy -- -D warnings`, `just ui-test`.
