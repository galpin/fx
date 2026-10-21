## Decisions

- `drive::diff(ctx, number)` reads the log, bails unless `log::live`, takes `base` from the `Started` event (via `current`/`log::current(&events).first()`), and bails if the worktree directory is missing, saying to run `fx build N`.
- The merge base comes from the existing captured `git(worktree, ["merge-base", base, "HEAD"])`. The diff itself runs through a new `git::show(dir, args)` that spawns `git` with inherited stdio and fails on a non-zero exit. No `--color` or pager flags: git applies `color.ui`, `core.pager` and its own terminal checks, which gives the terminal behaviour for free and plain output when piped.
- Alternative rejected: capturing the output and paging it ourselves. It reimplements what git does and loses the person's git configuration.
