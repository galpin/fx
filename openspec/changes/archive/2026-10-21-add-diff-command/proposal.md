## Why

A person reviewing a change in progress has to open its worktree and run `git diff` themselves. `fx diff 12` does it from anywhere in the repository.

## What Changes

- Add `fx diff <issue>`, which runs `git diff` in the issue's worktree, against the point where the change branched from its base branch.
- Git inherits the terminal, so git itself decides on colour and paging, as for a native `git diff`. Colour and the pager are therefore possible, and are not an extra feature: on a terminal the diff is coloured and paged, and piped it is plain.
- An issue with no live change (never started, merged or dropped) fails with `#12 has no change to diff`, as `fx drop` does for its own case.
- README: a row in the command table and an `fx diff` section.

Decisions the issue left open:
- **Against what:** the merge base of the recorded `base` branch and the worktree's `HEAD`, compared with the working tree. This shows commits and uncommitted edits to tracked files together, and leaves out whatever the base branch gained since the change began.
- **Not shown:** untracked files, as with `git diff`. The command does not touch the index, so it is safe to run while a build is going.

Out of scope: editing, applying or reviewing the diff; options passed through to git.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `change`: adds the `fx diff` command.

## Impact

`src/main.rs` (new subcommand), `src/drive.rs` (the command), `src/git.rs` (a git call with inherited stdio), `README.md`, `tests/change.rs`.
