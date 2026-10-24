## ADDED Requirements

### Requirement: A failed archive is a failed check

When archiving the change's proposal fails during `fx merge`, factory SHALL record a failed check named `archive` carrying the tail of openspec's output, and SHALL NOT abort with an error. The change then goes back to a builder like any other failed check, and the next `fx merge` retries the archive. A failed archive SHALL leave the change's files as they were.

#### Scenario: The delta drifted from the base
- **WHEN** the checks pass and `openspec archive` refuses because the base changed a requirement the change's spec delta modifies
- **THEN** the log has a checked event that failed on `archive` with the tail of openspec's output, and `fx merge` does not abort with an error

#### Scenario: A builder fixes the delta
- **WHEN** the change has a failed `archive` check
- **THEN** `fx go` gives openspec's output to a builder as a fix attempt, and the next `fx merge` archives again

## MODIFIED Requirements

### Requirement: Conflicts with the base

When rebasing onto the base stops on conflicts, `fx merge` SHALL send a builder to resolve them. It SHALL decide whether a rebase is still in progress from git's own state, the `rebase-merge` or `rebase-apply` directory in the worktree's git dir, and not from `REBASE_HEAD`, which git can leave behind after a finished rebase. The builder's goal SHALL tell it to refresh the change's spec delta when the base changed a spec that the change also modifies.

#### Scenario: The builder resolves the conflict
- **WHEN** a rebase stops on a conflict and the builder completes it
- **THEN** the change returns to be checked again, the rebase is not aborted, and the person is not asked to rebase by hand

#### Scenario: The builder leaves the rebase unfinished
- **WHEN** a rebase directory is still present after the builder step
- **THEN** fx aborts the rebase and tells the person to rebase by hand

#### Scenario: The base changed a spec the change modifies
- **WHEN** a builder is sent to resolve conflicts
- **THEN** its goal says to refresh the delta under `openspec/changes/<name>/specs` so it carries the base's text and scenarios
