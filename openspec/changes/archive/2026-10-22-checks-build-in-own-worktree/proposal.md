## Why

The `lint` and `test` checks in `.factory/settings.jsonc` set `CARGO_TARGET_DIR=$HOME/.factory/target/factory`, so every worktree builds into one directory. Changes running checks at once overwrite each other's `debug/fx` and fake binaries, and the CLI tests run another change's code (#11 saw 31 failures and a hang while #34 and #38 ran).

## What Changes

- Remove `CARGO_TARGET_DIR` from the `lint` and `test` checks, so cargo builds into `<worktree>/target`, which `.gitignore` already ignores.
- Replace the comment above the checks: each worktree builds into its own `target`.
- Each worktree's first build is slower. Nothing is shared, so changes cannot break each other.
- No fx code changes. `git worktree remove --force` in `remove_worktree` deletes the ignored `target` with the worktree on merge and drop, so nothing piles up. Worktree paths are `worktrees/<issue number>`, unique per live change.

## Capabilities

### New Capabilities

### Modified Capabilities

- `change`: checks of one change build and run only that change's binaries.

## Impact

- `.factory/settings.jsonc` only.
- The per-worktree directory under `$HOME/.factory/target` was not chosen over `<worktree>/target` because that needs new cleanup code in `src/drive.rs`. If agent sandboxes cannot write to the worktree's `target`, revisit.
