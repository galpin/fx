## RENAMED Requirements

- FROM: `### Requirement: Split at proposing`
- TO: `### Requirement: Explore at proposing`

## MODIFIED Requirements

### Requirement: Explore at proposing

When the proposer finds one ask too big for one change, it SHALL report an `explore` reason and no proposal. factory SHALL then label the issue `fx: parent`, comment "**This issue is too big for one change.** {reason} Explore it in `fx ui` to break it down.", drop the change, and not add `fx: needs you`.

#### Scenario: Too big
- **WHEN** the proposer reports `explore`
- **THEN** the issue gets `fx: parent` and the comment, and the change is gone

#### Scenario: Both set
- **WHEN** the proposer reports both `explore` and a `proposal`
- **THEN** the report is rejected as invalid

### Requirement: Skipping approval

`fx go <n> --skip-approval` SHALL start or continue #n without stopping for approval, so the person's first stop is the merge. For an issue with no change, factory SHALL propose and build. For a change waiting for approval, factory SHALL approve it and build. Either way factory SHALL record the approval in the log as automatic and still print the proposal's summary and estimate. A proposal the proposer reports as explore SHALL still stop. `--skip-approval` SHALL NOT be combined with `--yolo`.

#### Scenario: Involved only at the end
- **WHEN** a person runs `fx go 12 --skip-approval` on an issue with no change
- **THEN** factory proposes, builds, checks and reviews #12, and the first prompt is `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`

#### Scenario: A change waiting for approval
- **WHEN** #12's change waits for approval and a person runs `fx go 12 --skip-approval`
- **THEN** the log records an automatic approval, factory does not ask `Approve?`, and the first prompt is `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`
