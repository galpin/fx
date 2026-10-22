## ADDED Requirements

### Requirement: Checks build in their own worktree

The checks of a change SHALL build and run only that change's binaries. Factory's own checks SHALL NOT point two worktrees at one Cargo target directory, and a change's build output SHALL be removed with its worktree.

#### Scenario: Two changes run checks at once
- **WHEN** the checks of #11 and #34 overlap
- **THEN** each runs the `fx` and fake binaries built from its own worktree

#### Scenario: A change is merged or dropped
- **WHEN** the change's worktree is removed
- **THEN** its build output is gone with it
