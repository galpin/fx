## 1. Command

- [x] 1.1 Add `git::show(dir, args)` in `src/git.rs`: run git with inherited stdio, error on non-zero exit.
- [x] 1.2 Add `drive::diff` in `src/drive.rs` and `Command::Diff { issue }` in `src/main.rs`, as designed.

## 2. Test

- [x] 2.1 In `tests/change.rs`, with a scripted agent and fake `gh`: a started change with one commit and one uncommitted edit prints both in plain colourless output; an issue with no change exits `1` with `has no change to diff`.

## 3. Docs

- [x] 3.1 README: add the `fx diff 12` row to the command table and an `### fx diff` section (what it compares against, untracked files not shown).
- [ ] 3.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
