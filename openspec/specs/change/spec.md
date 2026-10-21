# change Specification

## Purpose
TBD - created by archiving change add-change. Update Purpose after archive.

## Requirements

### Requirement: fx shape

`fx shape <n>` SHALL triage #n first when it has no fresh `ready` verdict, and stop there for any other verdict. It SHALL then label #n `fx: queued`, make its change (a branch and worktree from the person's current branch), run setup, and have the shaper write an OpenSpec proposal, labelled `fx: shaping`. It SHALL refuse an issue that already has a live change.

#### Scenario: Shaping a ready issue
- **WHEN** a person runs `fx shape 12` on a ready issue
- **THEN** #12's change has a worktree whose first commit is a valid OpenSpec proposal

### Requirement: Approval

After shaping, factory SHALL print the proposal's summary, its estimate and its overlaps, label the issue `fx: proposed` and `fx: needs you`, and ask `Approve? [y]es / [r]evise / [d]rop / [l]ater`. Yes SHALL assign the issue to the person and build. Revise SHALL ask for notes and shape again. Drop SHALL drop the change. Later SHALL exit.

#### Scenario: Revise
- **WHEN** the person answers `r` with notes
- **THEN** the shaper revises the proposal with those notes and factory asks again

### Requirement: Skipping approval

`fx shape <n> --skip-approval` SHALL shape #n and build it without stopping for approval, so the person's first stop is the merge. factory SHALL record the approval as automatic and still print the proposal's summary and estimate. A proposal the shaper marks as a split SHALL still stop.

#### Scenario: Involved only at the end
- **WHEN** a person runs `fx shape 12 --skip-approval`
- **THEN** factory shapes, builds, checks and reviews #12, and the first prompt is `Merge? [y]es / [l]ater`

### Requirement: The estimate

The estimate SHALL be worked out from the ledger, never by a bot. With fewer than five merged changes in the project, there SHALL be no estimate.

#### Scenario: No history
- **WHEN** a project has no merged changes
- **THEN** the approval prompt says there is no estimate yet

### Requirement: Split at shaping

When the shaper finds one ask too big for one change, factory SHALL label the issue `fx: split`, comment with the proposed sub-issues in order, and drop the change.

#### Scenario: Too big
- **WHEN** the shaper reports a split
- **THEN** the issue gets `fx: split` and a comment, and the change is gone

### Requirement: fx build carries a change on

`fx build <n>` SHALL carry #n's change on from where it stands, whether stopped or waiting on the person, asking at each stop. It SHALL refuse an issue with no live change unless `--yolo` is given.

#### Scenario: Resuming a stopped build
- **WHEN** a build was interrupted and the person runs `fx build 12`
- **THEN** factory reruns the interrupted step in the same worktree

### Requirement: The fixed stages

After approval, a change SHALL go through, in order: build, checks, verify when a verify skill is set, the checkpoint when `checkpoints` is `after build`, review, fixes for findings, checks again, the message, and the merge prompt. No bot SHALL skip or reorder them.

#### Scenario: A change that passes
- **WHEN** the builder is done, the checks pass, and review finds nothing
- **THEN** the scribe writes the message, the issue is labelled `fx: ready to merge` and `fx: needs you`, and factory asks `Merge? [y]es / [l]ater`

### Requirement: Checks and fixes

factory SHALL run the checks itself, in order, in the worktree, stopping at the first failure. A failure SHALL get up to two fix steps, the second on the `strong` tier, before the lead decides.

#### Scenario: A test fails twice
- **WHEN** the checks fail after the build and after the first fix
- **THEN** factory runs a second fix on `strong`

### Requirement: Findings

Review findings SHALL each be fixed or waived with a reason before a change is ready. A change SHALL NOT be ready with an open finding.

#### Scenario: A finding left open
- **WHEN** the fix step leaves a finding unresolved
- **THEN** the lead decides it

### Requirement: The lead

The lead SHALL be called when a step is stuck, checks fail after two fixes, or a finding stays open. It SHALL choose one tool the change's state allows: `run_step`, `waive_finding`, `ask_you` or `give_up`. Each call SHALL spend one of six; at zero it SHALL only be offered `ask_you` and `give_up`. `give_up` SHALL label the issue `fx: failed`, print the reason, and exit `1`, keeping the worktree.

#### Scenario: The lead asks
- **WHEN** the lead calls `ask_you` with options
- **THEN** factory asks the person in the terminal, with the recommended option marked, and gives the answer to the lead

### Requirement: The message

The scribe SHALL write a Conventional Commit message whose type follows the issue's kind. factory SHALL check its header and send a bad one back once.

#### Scenario: A bug
- **WHEN** the change fixes a bug
- **THEN** the message's type is `fix`

### Requirement: Yolo

`fx build <n> --yolo` SHALL start a change for an issue with none and build it without triage, a proposal or approval, without OpenSpec if need be. Checks, verify, review and the merge prompt SHALL still apply.

#### Scenario: A typo
- **WHEN** a person runs `fx build 30 --yolo`
- **THEN** the builder works from the issue's body and the change still goes through checks and review

### Requirement: fx drop

`fx drop <n>` SHALL ask to confirm, then remove the change's worktree and branch, remove factory's stage labels, `fx: queued` and `fx: needs you`, and record the drop. It SHALL keep the issue open with its triage, keep the costs, and refuse without a terminal.

#### Scenario: Dropping
- **WHEN** the person confirms `fx drop 12`
- **THEN** #12's worktree and branch are gone and #12 has no `fx:` stage label

### Requirement: A revision after approval is checked again

A revision made after approval SHALL clear the change's review and its commit message, so the change is verified, reviewed and given a fresh message before it is ready to merge.

#### Scenario: Revised at the merge stop
- **WHEN** the person revises a reviewed change that has a commit message
- **THEN** the next steps are a builder step, then verify, review and message, and only then merge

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
