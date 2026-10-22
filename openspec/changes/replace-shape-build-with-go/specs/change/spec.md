## REMOVED Requirements

### Requirement: fx shape
**Reason**: Replaced by `fx go`, which also covers continuing a change.
**Migration**: Run `fx go <n>`.

### Requirement: fx build carries a change on
**Reason**: Replaced by `fx go`.
**Migration**: Run `fx go <n>`.

## ADDED Requirements

### Requirement: fx go

`fx go <n>` SHALL start or continue #n's change until it needs the person. With no live change, it SHALL triage #n first when it has no fresh `ready` verdict, and stop there for any other verdict. It SHALL then label #n `fx: queued`, make its change (a branch and worktree from the person's current branch), run setup, and have the shaper write an OpenSpec proposal, labelled `fx: shaping`, and stop for approval. With a live change, it SHALL carry the change on from where it stands, whether stopped or waiting on the person, asking at each stop, and SHALL NOT triage again. `fx shape` and `fx build` SHALL NOT exist.

#### Scenario: A ready issue with no change
- **WHEN** a person runs `fx go 12` on a ready issue with no change
- **THEN** #12's change has a worktree whose first commit is a valid OpenSpec proposal, and factory asks `Approve?`

#### Scenario: No verdict yet
- **WHEN** a person runs `fx go 12` on an issue with no verdict
- **THEN** factory triages it and goes on only if the verdict is `ready`

#### Scenario: Resuming a stopped change
- **WHEN** a change was interrupted and the person runs `fx go 12`
- **THEN** factory reruns the interrupted step in the same worktree

#### Scenario: Old commands
- **WHEN** a person runs `fx shape 12` or `fx build 12`
- **THEN** fx exits with a usage error

## MODIFIED Requirements

### Requirement: Skipping approval

`fx go <n> --skip-approval` SHALL start or continue #n without stopping for approval, so the person's first stop is the merge. For an issue with no change, factory SHALL propose and build. For a change waiting for approval, factory SHALL approve it and build. Either way factory SHALL record the approval in the log as automatic and still print the proposal's summary and estimate. A proposal the shaper marks as a split SHALL still stop. `--skip-approval` SHALL NOT be combined with `--yolo`.

#### Scenario: Involved only at the end
- **WHEN** a person runs `fx go 12 --skip-approval` on an issue with no change
- **THEN** factory shapes, builds, checks and reviews #12, and the first prompt is `Merge? [y]es / [l]ater`

#### Scenario: A change waiting for approval
- **WHEN** #12's change waits for approval and a person runs `fx go 12 --skip-approval`
- **THEN** the log records an automatic approval, factory does not ask `Approve?`, and the first prompt is `Merge? [y]es / [l]ater`

### Requirement: Yolo

`fx go <n> --yolo` SHALL start a change for an issue with none and build it without triage, a proposal or approval, without OpenSpec if need be. It SHALL refuse an issue that already has a live change. Checks, verify, review and the merge prompt SHALL still apply.

#### Scenario: A typo
- **WHEN** a person runs `fx go 30 --yolo`
- **THEN** the builder works from the issue's body and the change still goes through checks and review

#### Scenario: A change exists
- **WHEN** a person runs `fx go 30 --yolo` and #30 has a live change
- **THEN** fx refuses and tells the person to run `fx go 30`
