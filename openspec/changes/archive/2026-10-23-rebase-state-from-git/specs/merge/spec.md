## ADDED Requirements

### Requirement: Conflicts with the base

When rebasing onto the base stops on conflicts, `fx merge` SHALL send a builder to resolve them. It SHALL decide whether a rebase is still in progress from git's own state, the `rebase-merge` or `rebase-apply` directory in the worktree's git dir, and not from `REBASE_HEAD`, which git can leave behind after a finished rebase.

#### Scenario: The builder resolves the conflict
- **WHEN** a rebase stops on a conflict and the builder completes it
- **THEN** the change returns to be checked again, the rebase is not aborted, and the person is not asked to rebase by hand

#### Scenario: The builder leaves the rebase unfinished
- **WHEN** a rebase directory is still present after the builder step
- **THEN** fx aborts the rebase and tells the person to rebase by hand
