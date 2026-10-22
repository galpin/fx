## 1. Read the verdict from GitHub

- [x] 1.1 Make the `fx:issue` marker in `src/triage.rs` public and add `triaged_on_github` in `src/issues.rs`.
- [x] 1.2 Use it in `standing` and `waiting_for_triage` so a logged verdict wins and a GitHub verdict is never stale.

## 2. Tests and docs

- [x] 2.1 Add tests in `tests/triage.rs` for `fx issues` and `fx triage --all` on a marker-body issue with an empty log, and for an untouched issue still showing `not triaged`.
- [x] 2.2 Update the `fx issues` and `fx triage` sections of `README.md` to say a verdict on GitHub counts when the log has none.
- [x] 2.3 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
