## Context

`drive::diff` already finds the live change and its worktree, and fails when either is missing. `fx path` needs the same checks.

## Decisions

- **Name: `path`.** It matches the short verbs (`diff`, `open`). `cd` would mislead, since a child process cannot change the shell's directory.
- **Shared helper.** Move the live-change check and the worktree-exists check out of `diff` into one helper that returns the change's base branch and worktree path. `diff` and `path` both call it. The no-change message names the command's purpose (`has no change to diff`, `has no change`), so the helper takes the message tail or `diff` keeps its own wording; the builder keeps `diff`'s messages unchanged.
- **Plain output.** `path` prints with `std::println!`, not the styled `out` helpers, so the output is the bare path and command substitution works. Errors use the usual `bail!` path to stderr with exit `1`.
- **No lock.** `path` only reads the log, as `diff` does.
