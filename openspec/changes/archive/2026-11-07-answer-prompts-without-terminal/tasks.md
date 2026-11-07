## 1. Answering prompts

- [x] 1.1 Add `--approve` to `fx go` (conflicts with `--skip-approval` and `--yolo`) and thread it to `Steps::approve`; test in `tests/change.rs` with stdin not a terminal, including several issues and a change not waiting
- [x] 1.2 Add `--yes` to `fx merge`, answering only yes at `Merge?`; test with stdin not a terminal
- [x] 1.3 Add `--yes` to `fx drop`; replace the no-terminal bail with a printed hint and exit `0`; test both
- [x] 1.4 Name the flag in the Approve and Merge stop lines; test that stdin `/dev/null` exits `0` with the hint and leaves no lock

## 2. JSON state

- [x] 2.1 Add `--json` to `fx issues`, printing the array of records; test open and `--closed`
- [x] 2.2 Add `--json` to `fx show`, adding `body` and `comments`; test it, and the missing issue still exits `1`

## 3. Docs

- [x] 3.1 Update README (`fx go`, `fx merge`, `fx drop`, `fx issues`, `fx show`), `docs/concepts.md` and CHANGELOG Unreleased > Added `(#234)`
- [x] 3.2 Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`
