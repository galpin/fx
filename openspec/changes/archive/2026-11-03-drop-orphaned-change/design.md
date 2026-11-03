## Context

`decide` takes the lock, then calls `gh.view` for every action, though only some use the issue. `drop_now` discards (removes the worktree and branch, appends `Event::Dropped`) then calls `gh.label`, which starts with its own `gh.view`. On a deleted issue both fail. The pruned worktree is not the blocker: `remove_worktree` checks that it exists and ignores a failed `git branch -D`.

## Decisions

- In `decide`, handle `Decision::Drop` before `gh.view`, calling `drop_now` with what the log gives it. `Steps` needs an issue only for the other decisions, so view stays after the Drop arm.
- In `drop_now`, a label failure is ignored only when the error is a deleted issue. Detect it by the "Could not resolve to an Issue" text in `gh`'s stderr, which the error already carries, as a small `gh::is_gone(&anyhow::Error)` beside `PERMANENT_SIGNS`. A transient failure still returns the error, since the issue still exists and keeps its labels. The drop is already recorded by then, as today.
- No retry or other best-effort handling: a deleted issue is the only case with nothing to clean up.

## Risks

The check depends on `gh`'s wording. If it changes, Drop fails on a deleted issue as it does now, no worse. Other agent-view steps (the drive loop) also call `gh.view`; they are out of scope, since a dropped change leaves the live set.
