## ADDED Requirements

### Requirement: Diff shows the change so far

`fx diff <issue>` SHALL print `git diff` of the issue's live change, run in the change's worktree against the merge base of the change's base branch and the worktree's `HEAD`, so that commits and uncommitted edits to tracked files both appear. Git SHALL write straight to the terminal, so colour and paging follow the person's git configuration, and piped output SHALL be plain. An issue with no live change SHALL fail with `#N has no change to diff` and exit `1`.

#### Scenario: A change with work in it
- **WHEN** a person runs `fx diff 12` and #12's change has a commit and an uncommitted edit
- **THEN** fx prints both in one diff, taken from the worktree

#### Scenario: Output is piped
- **WHEN** a person pipes `fx diff 12` to another command
- **THEN** the diff is plain text with no colour codes

#### Scenario: No change
- **WHEN** a person runs `fx diff 12` and #12 has no live change
- **THEN** fx says `#12 has no change to diff` and exits `1`
