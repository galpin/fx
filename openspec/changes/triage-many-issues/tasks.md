## 1. Command

- [x] 1.1 In `src/main.rs`, make `Command::Triage` take `issues: Vec<u64>` (at least one) with help text that names the multi-issue form, and update the README's `fx triage` section.
- [x] 1.2 Triage each distinct number in order, printing each failure with its issue number and continuing; offer `Shape it now?` only when one number was given; return an error at the end if any failed.

## 2. Tests

- [x] 2.1 In `tests/triage.rs`, add a test that triages two issues in one command and checks each gets its verdict, labels, body and comment.
- [x] 2.2 Add a test where the first of two issues has a live change: the second is still triaged and the exit is non-zero.
- [x] 2.3 Run `cargo test`, `cargo clippy -- -D warnings` and `cargo fmt`.
