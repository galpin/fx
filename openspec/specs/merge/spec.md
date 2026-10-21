# merge Specification

## Purpose
TBD - created by archiving change add-merge. Update Purpose after archive.

## Requirements

### Requirement: fx merge

`fx merge <n>` SHALL refuse a change that is not ready. It SHALL rebase the change onto its base branch, run the checks and verify again, show the commit message, and ask `Merge? [y]es / [e]dit message / [r]evise / [l]ater`. Revise SHALL ask what should change and send the notes to the builders.

#### Scenario: Not ready
- **WHEN** a person runs `fx merge 12` while #12 is building
- **THEN** fx refuses and says how to carry the change on

#### Scenario: Revising at the merge stop
- **WHEN** the person answers `r` and says what should change
- **THEN** the notes go to the builders and the change is not merged

### Requirement: One commit, never pushed

On yes, factory SHALL archive the change's proposal and make one commit on the base branch holding the change and the archive, with the scribe's message ending `Fixes #<n>`. It SHALL never push.

#### Scenario: Merged
- **WHEN** the person answers `y`
- **THEN** the base branch has one new commit whose message ends `Fixes #12`, and nothing is pushed

### Requirement: The person's checkout is safe

When the person's checkout is on the base branch, factory SHALL fast-forward it, and SHALL refuse if that would overwrite their edits. Otherwise it SHALL update the branch without touching the checkout.

#### Scenario: Uncommitted edits in the way
- **WHEN** the checkout is on the base with an uncommitted edit to a file the change touches
- **THEN** the merge refuses and the edit is untouched

### Requirement: Cleanup

After the commit, factory SHALL remove the change's worktree and branch, label the issue `fx: merged`, remove `fx: needs you`, and record the merge.

#### Scenario: After merge
- **WHEN** a merge completes
- **THEN** the worktree is gone and the issue carries `fx: merged`

### Requirement: An edited message

An edited message SHALL still be a Conventional Commit; factory SHALL ask again when it is not.

#### Scenario: A bad edit
- **WHEN** the person saves a message with no type
- **THEN** factory says why and asks again
