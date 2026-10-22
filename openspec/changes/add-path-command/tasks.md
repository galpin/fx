## 1. Command

- [x] 1.1 In `src/drive.rs`, move `diff`'s live-change and worktree-exists checks into a helper returning the base branch and worktree path; `diff` keeps its messages and behaviour.
- [x] 1.2 Add `drive::path`, which uses the helper and prints the worktree path with a plain `println!`.
- [x] 1.3 In `src/main.rs`, add `Path { issue: u64 }` with a doc comment for `--help`, dispatched to `drive::path`.
- [x] 1.4 Add a test in `tests/` for `fx path`: prints the bare path for a live change, and exits `1` with stderr and empty stdout for no change and for a missing worktree.

## 2. Docs

- [ ] 2.1 In README.md, add `fx path 12` to the command table and a `### fx path` section after `fx diff`.
- [ ] 2.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
