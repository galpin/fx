## 1. Server

- [x] 1.1 `src/api.rs`: `POST /api/issues/:n/triage` calls `triage::triage` and answers `{}`; `tests/ui.rs` with a scripted triager and the fake `gh`: a ready verdict gives `fx: ready`, the kind label and a comment, no `fx: queued` label and no `started` event; an issue with a live change is refused with the CLI's message and left unchanged. `cargo test` passes.

## 2. Page

- [x] 2.1 `App.tsx` keeps the set of issues being triaged and a `triage` handler that posts through `act`, adding and removing the number around it; `Issues.tsx` shows Triage next to Queue when the issue is not live, queued or merged, and `Triaging…` in place of both while the number is in the set. Add the reader's states to the gallery if it lists them. `npm run typecheck --prefix ui` and `just ui-test` pass.

## 3. Checks

- [x] 3.1 `just ui`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `just design-check`, `openspec validate add-ui-triage --strict` pass.
- [x] 3.2 Compare the reader's Triage, Triaging and failed states in Latte and Mocha; verify reduced motion and keyboard access. The Triaging dot is static and uses theme tokens, both buttons are native, and a failed triage keeps its error and brings Queue and Triage back.
