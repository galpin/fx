## MODIFIED Requirements

### Requirement: Approval

After proposing, factory SHALL print the proposal's summary, its estimate and its overlaps, label the issue `fx: proposed` and `fx: needs you`, and ask `Approve? [y]es / [o]pen / [r]evise / [d]rop / [l]ater`. Yes SHALL assign the issue to the person and build. Open SHALL open the pull request and ask again. Revise SHALL ask for notes and propose again. Drop SHALL drop the change. Later SHALL exit.

#### Scenario: Revise
- **WHEN** the person answers `r` with notes
- **THEN** the proposer revises the proposal with those notes and factory asks again

### Requirement: Skipping approval

`fx go <n> --skip-approval` SHALL start or continue #n without stopping for approval, so the person's first stop is the merge. For an issue with no change, factory SHALL propose and build. For a change waiting for approval, factory SHALL approve it and build. Either way factory SHALL record the approval in the log as automatic and still print the proposal's summary and estimate. A proposal the proposer marks as a split SHALL still stop. `--skip-approval` SHALL NOT be combined with `--yolo`.

#### Scenario: Involved only at the end
- **WHEN** a person runs `fx go 12 --skip-approval` on an issue with no change
- **THEN** factory proposes, builds, checks and reviews #12, and the first prompt is `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`

#### Scenario: A change waiting for approval
- **WHEN** #12's change waits for approval and a person runs `fx go 12 --skip-approval`
- **THEN** the log records an automatic approval, factory does not ask `Approve?`, and the first prompt is `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`

### Requirement: The fixed stages

After approval, a change SHALL go through, in order: build, checks, verify when a verify skill is set, the checkpoint when `checkpoints` is `after build`, review, fixes for findings, checks again, the message, and the merge prompt. No bot SHALL skip or reorder them.

#### Scenario: A change that passes
- **WHEN** the builder is done, the checks pass, and review finds nothing
- **THEN** the scribe writes the message, the issue is labelled `fx: ready to merge` and `fx: needs you`, and factory asks `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`
