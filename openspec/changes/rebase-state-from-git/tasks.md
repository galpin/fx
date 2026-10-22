## 1. Detect rebases from git state

- [ ] 1.1 Add `rebase_in_progress(worktree)` to `src/merge.rs`, testing `rebase-merge` and `rebase-apply` via `git rev-parse --git-path`, resolved against the worktree
- [ ] 1.2 Use it in both `REBASE_HEAD` checks in `land`; leave the branching unchanged

## 2. Test

- [x] 2.1 Add a test where the scripted builder resolves a conflict and runs `git rebase --continue`; assert `land` returns to be checked again with no abort and no "by hand" message
- [ ] 2.2 Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`
