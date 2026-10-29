## 1. Page

- [ ] 1.1 In `ui/src/App.tsx`, make `onAnswer` post the answers and, only if that succeeded, call `triage(n)`; return the result of the answers post.
- [ ] 1.2 In `ui/src/components/Issues.tsx`, do not render `Questions` while the issue is `triaging`.
- [ ] 1.3 In `ui/src/components/Issues.test.tsx`, test that the form is absent while the issue is triaging, and in the test that covers `App` flow (or a new one) that a successful submit posts answers then triage, and a failed answers post does not triage.

## 2. Finish

- [ ] 2.1 Add a Fixed line to `CHANGELOG.md` ending `(#137)`.
- [ ] 2.2 `just ui-test`, `cargo test`, `cargo clippy -- -D warnings`.
