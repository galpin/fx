## Decision

Add `rebase_in_progress(worktree: &Path) -> bool` in `src/merge.rs`. For each of `rebase-merge` and `rebase-apply` it runs `git rev-parse --git-path <name>`, joins the output onto the worktree (the path may be relative to it, or absolute), and tests `is_dir()`.

`git rev-parse --git-path` is needed because in a linked worktree the git dir is `.git/worktrees/<name>`, not `<worktree>/.git`.

The first check keeps its meaning: not in progress means bail with "rebasing … failed"; in progress means send a builder. The second: still in progress means abort and return `later`; otherwise return `Ok(true)`.

`src/init.rs` also rebases but aborts on any failure and never checks `REBASE_HEAD`, so it is unchanged.
