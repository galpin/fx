## ADDED Requirements

### Requirement: Approving without a prompt

`fx go <n> --approve` SHALL, for a change waiting for approval, print the proposal as at `Approve?`, record the approval as not automatic, assign the issue to the person and build. For an issue with no change it SHALL propose first. For a change not waiting for approval it SHALL have no effect. A proposal the proposer reports as explore SHALL still stop.

#### Scenario: Waiting for approval
- **WHEN** #12's change waits for approval and an agent runs `fx go 12 --approve` with stdin not a terminal
- **THEN** the log records a non-automatic approval and fx builds the change to the next stop

## MODIFIED Requirements

### Requirement: fx drop

`fx drop <n>` SHALL ask to confirm, or skip the question with `--yes`, then remove the change's worktree and branch, remove factory's stage labels, `fx: queued` and `fx: needs you`, and record the drop. It SHALL keep the issue open with its triage and keep the costs. Without a terminal and without `--yes`, it SHALL print that `fx drop <n> --yes` drops it, exit `0` and drop nothing. A change whose issue no longer exists on GitHub SHALL still be dropped: the worktree, if present, and the branch are removed, the label step is skipped and the drop is recorded. A label failure for any other reason SHALL be reported.

#### Scenario: Dropping
- **WHEN** the person confirms `fx drop 12`
- **THEN** #12's worktree and branch are gone and #12 has no `fx:` stage label

#### Scenario: Dropping without a terminal
- **WHEN** an agent runs `fx drop 12 --yes` with stdin not a terminal
- **THEN** #12's change is dropped

#### Scenario: No terminal, no flag
- **WHEN** `fx drop 12` runs with stdin not a terminal
- **THEN** fx prints how to answer, exits `0` and the change is untouched

#### Scenario: Orphaned change
- **WHEN** #12's issue was deleted on GitHub and its worktree pruned, and the person drops #12's change
- **THEN** the drop is recorded and the change leaves the live set

#### Scenario: GitHub unreachable
- **WHEN** the labels cannot be removed because `gh` fails with a network error
- **THEN** Drop reports the error
