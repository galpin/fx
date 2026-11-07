# change Specification

## Purpose
TBD - created by archiving change add-change. Update Purpose after archive.

## Requirements

### Requirement: Approval

After proposing, factory SHALL print the proposal's summary, its estimate and its overlaps, label the issue `fx: proposed` and `fx: needs you`, and ask `Approve? [y]es / [o]pen / [r]evise / [d]rop / [l]ater`. Yes SHALL assign the issue to the person and build. Open SHALL open the pull request and ask again. Revise SHALL ask for notes and propose again. Drop SHALL drop the change. Later SHALL exit.

#### Scenario: Revise
- **WHEN** the person answers `r` with notes
- **THEN** the proposer revises the proposal with those notes and factory asks again

### Requirement: Skipping approval

`fx go <n> --skip-approval` SHALL start or continue #n without stopping for approval, so the person's first stop is the merge. For an issue with no change, factory SHALL propose and build. For a change waiting for approval, factory SHALL approve it and build. Either way factory SHALL record the approval in the log as automatic and still print the proposal's summary and estimate. A proposal the proposer reports as explore SHALL still stop. `--skip-approval` SHALL NOT be combined with `--yolo`.

#### Scenario: Involved only at the end
- **WHEN** a person runs `fx go 12 --skip-approval` on an issue with no change
- **THEN** factory proposes, builds, checks and reviews #12, and the first prompt is `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`

#### Scenario: A change waiting for approval
- **WHEN** #12's change waits for approval and a person runs `fx go 12 --skip-approval`
- **THEN** the log records an automatic approval, factory does not ask `Approve?`, and the first prompt is `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`

### Requirement: The estimate

The estimate SHALL be worked out from the ledger, never by a bot. With fewer than five merged changes in the project, there SHALL be no estimate. factory SHALL work it out once, record it on the `proposed` event, and print that recorded estimate at approval. For a change whose `proposed` event recorded none, factory SHALL print no estimate line.

#### Scenario: No history
- **WHEN** a project has no merged changes
- **THEN** the approval prompt says there is no estimate yet

#### Scenario: Printed is recorded
- **WHEN** more changes merge between proposing and approval
- **THEN** the approval prompt shows the range recorded on the `proposed` event, not a new one

### Requirement: The fixed stages

After approval, a change SHALL go through, in order: build, checks, verify when a verify skill is set, the checkpoint when `checkpoints` is `after build`, review, fixes for findings, checks again, the message, and the merge prompt. No bot SHALL skip or reorder them.

#### Scenario: A change that passes
- **WHEN** the builder is done, the checks pass, and review finds nothing
- **THEN** the scribe writes the message, the issue is labelled `fx: ready to merge` and `fx: needs you`, and factory asks `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`

### Requirement: Checks and fixes

factory SHALL run the checks itself, in order, in the worktree, stopping at the first failure. A failure SHALL get up to `limits.fixes` fix steps (default 2), the last on the `strong` tier, before the lead decides.

#### Scenario: A test fails twice
- **WHEN** `limits.fixes` is 2 and the checks fail after the build and after the first fix
- **THEN** factory runs a second fix on `strong`

#### Scenario: One fix allowed
- **WHEN** `limits.fixes` is 1 and the checks fail after the build
- **THEN** factory runs one fix on `strong`, and the lead decides if it fails again

### Requirement: Findings

Review findings SHALL each be fixed or waived with a reason before a change is ready. A change SHALL NOT be ready with an open finding.

#### Scenario: A finding left open
- **WHEN** the fix step leaves a finding unresolved
- **THEN** the lead decides it

### Requirement: The lead

The lead SHALL be called when a step is stuck, checks fail after `limits.fixes` fixes, or a finding stays open. It SHALL choose one tool the change's state allows: `run_step`, `waive_finding`, `ask_you` or `give_up`. Up to `limits.lead_steps` calls (default 6) MAY run a step; after that it SHALL only be offered `ask_you` and `give_up`. `give_up` SHALL label the issue `fx: failed`, print the reason, and exit `1`, keeping the worktree.

#### Scenario: The lead asks
- **WHEN** the lead calls `ask_you` with options
- **THEN** factory asks the person in the terminal, with the recommended option marked, and gives the answer to the lead

#### Scenario: The lead's steps are used
- **WHEN** the lead has made `limits.lead_steps` calls
- **THEN** it is offered only `ask_you` and `give_up`

### Requirement: The message

The scribe SHALL write a Conventional Commit message whose type follows the issue's kind. factory SHALL check its header and send a bad one back once.

#### Scenario: A bug
- **WHEN** the change fixes a bug
- **THEN** the message's type is `fix`

### Requirement: Yolo

`fx go <n> --yolo` SHALL start a change for an issue with none and build it without triage, a proposal or approval, without OpenSpec if need be. It SHALL refuse an issue that already has a live change. Checks, verify, review and the merge prompt SHALL still apply.

#### Scenario: A typo
- **WHEN** a person runs `fx go 30 --yolo`
- **THEN** the builder works from the issue's body and the change still goes through checks and review

#### Scenario: A change exists
- **WHEN** a person runs `fx go 30 --yolo` and #30 has a live change
- **THEN** fx refuses and tells the person to run `fx go 30`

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

### Requirement: fx go

`fx go <n>` SHALL start or continue #n's change until it needs the person. With no live change, it SHALL triage #n first when it has no fresh `ready` verdict, and stop there for any other verdict. It SHALL then label #n `fx: queued`, make its change (a branch and worktree from the person's current branch), run setup, and have the proposer write an OpenSpec proposal, labelled `fx: proposing`, and stop for approval. With a live change, it SHALL carry the change on from where it stands, whether stopped or waiting on the person, asking at each stop, and SHALL NOT triage again. `fx shape` and `fx build` SHALL NOT exist.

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

### Requirement: Checks build in their own worktree

The checks of a change SHALL build and run only that change's binaries. Factory's own checks SHALL NOT point two worktrees at one Cargo target directory, and a change's build output SHALL be removed with its worktree.

#### Scenario: Two changes run checks at once
- **WHEN** the checks of #11 and #34 overlap
- **THEN** each runs the `fx` and fake binaries built from its own worktree

#### Scenario: A change is merged or dropped
- **WHEN** the change's worktree is removed
- **THEN** its build output is gone with it

### Requirement: A failed change can be resumed with notes

A change that failed SHALL stay on the floor, not driven, until it is resumed or dropped. Resuming SHALL need notes and SHALL be recorded as `resumed { notes }`. A change that failed after approval SHALL go to the lead with the notes as its trouble and a fresh trouble budget. A change whose proposal failed to validate SHALL go back to propose with the notes. Resuming SHALL move the issue's label from `fx: failed` to `fx: building` or `fx: proposing`. A dropped or merged change SHALL NOT be resumed.

#### Scenario: The lead gave up
- **WHEN** a change failed on `give_up` and the person resumes it with notes
- **THEN** the lead runs next with the notes as its trouble and `limits.lead_steps` steps, and #N is labelled `fx: building`

#### Scenario: The proposal did not validate
- **WHEN** a change failed on an invalid proposal and the person resumes it with notes
- **THEN** the proposer runs again with the notes and #N is labelled `fx: proposing`

#### Scenario: A failed change is not started
- **WHEN** the server fills the floor and #N's change has failed
- **THEN** it stays live and is not started

### Requirement: fx go asks about a failed change

`fx go <n>` on a failed change with a terminal SHALL show the reason it failed and ask `[r]esume with notes / [o]pen / [d]rop / [l]ater`. Resume SHALL ask for the notes. Without a terminal it SHALL stop and exit `1` as before.

#### Scenario: Resume at the prompt
- **WHEN** a person runs `fx go 12` on a failed change and chooses resume
- **THEN** fx asks for notes, logs `resumed` and carries the change on

#### Scenario: No terminal
- **WHEN** `fx go 12` runs on a failed change without a terminal
- **THEN** fx reports the failure and exits `1`

### Requirement: Explore at proposing

When the proposer finds one ask too big for one change, it SHALL report an `explore` reason and no proposal. factory SHALL then label the issue `fx: parent`, comment "**This issue is too big for one change.** {reason} Explore it in `fx ui` to break it down.", drop the change, and not add `fx: needs you`.

#### Scenario: Too big
- **WHEN** the proposer reports `explore`
- **THEN** the issue gets `fx: parent` and the comment, and the change is gone

#### Scenario: Both set
- **WHEN** the proposer reports both `explore` and a `proposal`
- **THEN** the report is rejected as invalid

### Requirement: Approving without a prompt

`fx go <n> --approve` SHALL, for a change waiting for approval, print the proposal as at `Approve?`, record the approval as not automatic, assign the issue to the person and build. For an issue with no change it SHALL propose first. For a change not waiting for approval it SHALL have no effect. A proposal the proposer reports as explore SHALL still stop.

#### Scenario: Waiting for approval
- **WHEN** #12's change waits for approval and an agent runs `fx go 12 --approve` with stdin not a terminal
- **THEN** the log records a non-automatic approval and fx builds the change to the next stop
