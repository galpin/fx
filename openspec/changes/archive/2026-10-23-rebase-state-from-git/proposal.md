## Why

`fx merge` decides whether a rebase is still going by looking for `REBASE_HEAD`. Git can leave that ref behind after a rebase finishes, so when a builder resolves a conflict, fx calls it unresolved, runs a no-op `git rebase --abort`, and tells the person to rebase by hand.

## What Changes

- `land` decides whether a rebase is in progress from git's own state: whether the `rebase-merge` or `rebase-apply` directory exists under `git rev-parse --git-path`. Both checks use it: the one before the builder step (did the rebase stop on conflicts) and the one after (did the builder finish).
- A test covers a resolved conflict where the scripted builder completes the rebase.

## Impact

- `src/merge.rs`: one helper, two call sites.
- Spec `merge`: new requirement for conflict handling.
