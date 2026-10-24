## Context

See proposal.md. `fx diff` already finds the live change's worktree and fork point (`drive::live_worktree`, `git merge-base`) and runs `git diff`; the page needs the text instead of the terminal.

## Goals / Non-Goals

**Goals:** the same diff the CLI shows; a renderer that uses the diff tokens.

**Non-Goals:** per-line comments, syntax colouring, untracked files.

## Decisions

- **Two `git` calls per request**, `diff` and `diff --name-only` against the same fork point, through the existing `git::git`. The page parses the diff once for the file list, the counts and the hunks; the server only adds which changed file was written last, from the worktree's modification times.
- **`parse-diff` on the page** turns the unified diff into files, hunks and lines; the page renders them itself with the tokens, since a diff library's own stylesheet would carry its own colours. A tiny dependency replaces a parser we would write.
- **The tab follows the bot**: it shows the changed file with the latest modification time, since the log does not record what a bot touched. A pick holds until the bot writes another file, then the tab follows again.
- **Polling while driven**: a builder edits for minutes between events, so the workspace refetches the diff every three seconds while the run is driven and the workspace is open.

## Risks / Trade-offs

- [A large diff rendered as one list] → fine for a change meant to be one commit; no virtualisation.
- [`git diff` twice every few seconds on a big repository] → only while the workspace is open on a driven run.
