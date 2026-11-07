# merge Specification

## Purpose
TBD - created by archiving change add-merge. Update Purpose after archive.

## Requirements

### Requirement: fx merge

`fx merge <n>` SHALL refuse a change that is not ready. It SHALL rebase the change onto the base branch as it stands on `origin`, run the checks and verify again, show the commit message, and ask `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`.

#### Scenario: Not ready
- **WHEN** a person runs `fx merge 12` while #12 is building
- **THEN** fx refuses and says how to carry the change on

#### Scenario: Work landed on the base meanwhile
- **WHEN** a commit reaches the base on `origin` after the change was built
- **THEN** the change is rebased onto it and that commit survives the merge

#### Scenario: Revising at the merge stop
- **WHEN** the person answers `r` and says what should change
- **THEN** the notes go to the builders and the change is not merged

### Requirement: Cleanup

After the pull request has merged, factory SHALL remove the change's worktree and local branch, delete the pushed branch on `origin` when it can, label the issue `fx: merged`, remove `fx: needs you`, and record the merge.

#### Scenario: After merge
- **WHEN** a merge completes
- **THEN** the worktree is gone and the issue carries `fx: merged`

### Requirement: An edited message

An edited message SHALL still be a Conventional Commit; factory SHALL ask again when it is not.

#### Scenario: A bad edit
- **WHEN** the person saves a message with no type
- **THEN** factory says why and asks again

### Requirement: Lands through a pull request

On yes, factory SHALL archive the change's proposal, push the change's branch to `origin`, use the change's pull request (opening one if there is none), and squash-merge it on GitHub with `gh`, with the scribe's message as the commit and its body ending `Fixes #<n>`, so the base gets one commit for the change. It SHALL push nothing else and SHALL NOT move the local base branch to land the change.

#### Scenario: Merged
- **WHEN** the person answers `y`
- **THEN** a pull request for the change is merged on GitHub, the base on `origin` has one new commit whose message ends `Fixes #12`, and the change's branch is the only thing pushed

#### Scenario: Run again after a stop
- **WHEN** a pull request for the change's branch is already open, or already merged
- **THEN** `fx merge` uses it instead of opening another, and records the merge if it has happened

### Requirement: A draft pull request follows the change

Once a change is proposed, factory SHALL push the change's branch and open a draft pull request against the base branch, and SHALL record its address in the event log. It SHALL push the branch again after each step, so the draft stays current, and print the pull request's address after proposing and when it shows the proposal, the checkpoint and `Merge?`. When GitHub cannot be reached, factory SHALL say so and carry on; the next step or the merge tries again.

#### Scenario: Proposed
- **WHEN** a change is proposed
- **THEN** its branch is on `origin`, a draft pull request is open, and fx prints its address

#### Scenario: Merged
- **WHEN** the person answers `y` at `Merge?`
- **THEN** the pull request, already ready, is squash-merged

#### Scenario: Somehow still a draft
- **WHEN** the person answers `y` at `Merge?` and the pull request is a draft
- **THEN** it is marked ready, then squash-merged

#### Scenario: GitHub out of reach while proposing
- **WHEN** the draft cannot be opened
- **THEN** the change carries on, and the merge opens the pull request

### Requirement: Draft means the bots are still working

The pull request SHALL stay a draft from proposing through build, checks and review. When the change reaches `Merge?`, the moment the issue is labelled `fx: ready to merge` and `fx: needs you`, factory SHALL mark the pull request ready for review with `gh`, then print its address and ask. Answering `revise` at `Merge?` SHALL turn the pull request back into a draft until the change reaches `Merge?` again. When GitHub cannot be reached, factory SHALL say so and carry on.

#### Scenario: Draft while the bots work
- **WHEN** a change is proposed, built, checked or reviewed
- **THEN** its pull request is a draft

#### Scenario: Ready at Merge?
- **WHEN** the change reaches `Merge?`
- **THEN** the pull request is marked ready before fx prints its address and asks

#### Scenario: Revise at Merge?
- **WHEN** the person answers `revise` at `Merge?` and gives notes
- **THEN** the pull request becomes a draft, and is marked ready again when the change reaches `Merge?` again

### Requirement: Every stop shows the pull request

Whenever fx stops for the person to review or decide (`Approve?`, the checkpoint `Go on?`, `Merge?`, a question from the lead, and any stop that labels the issue `fx: needs you`), it SHALL print the change's pull request address on the console just before it asks, as `pull request: <url>`. When the change has no pull request yet, it SHALL print nothing extra.

#### Scenario: A stop with a pull request
- **WHEN** fx asks `Merge?`, or puts a question from the lead to the person, for a change with a pull request
- **THEN** the line `pull request: <url>` is the last thing printed before the question

#### Scenario: No pull request yet
- **WHEN** fx stops for a change that has no pull request
- **THEN** no `pull request:` line is printed

### Requirement: Merged only once the pull request has merged

Factory SHALL record the merge, with the commit GitHub made, and label the issue `fx: merged` only after the pull request is merged. When `gh pr merge` fails with a GraphQL message, factory SHALL read the pull request's `mergeable` and `mergeStateStatus` and decide from them, not from the message's wording. When the status is `BLOCKED`, factory SHALL stop and say the pull request needs reviews or required checks. When the status is `BEHIND` or `DIRTY`, factory SHALL stop retrying and run the landing again from the fetch, at most once more per merge, and stop with an error if the pull request is still `BEHIND` or `DIRTY`. For any other status, including `UNKNOWN`, `CLEAN`, `UNSTABLE`, `HAS_HOOKS` and `DRAFT`, factory SHALL wait and retry. When `gh` fails with no GraphQL message because of a timeout, a reset connection or an HTTP 5xx, factory SHALL wait and retry without reading the state. Any other failure SHALL stop at once with the error. Factory SHALL wait 2, 4, 8, 16 and 30 seconds between attempts, `FX_MERGE_RETRY_WAIT_MS` replacing the 2 seconds as the base so that 0 makes every wait 0, and SHALL print once that it is waiting for GitHub to finish checking the pull request. When the retries run out, the error SHALL name the `mergeable` and `mergeStateStatus` last read. When the pull request is not merged, factory SHALL leave the change ready to merge and print the pull request's address and what to do next.

#### Scenario: The pull request cannot be opened or merged
- **WHEN** the push is rejected, `gh` is signed out, or branch protection refuses the merge
- **THEN** the message names the cause and the next step, the change stays ready to merge, and `fx merge 12` can be run again

#### Scenario: Waiting on GitHub
- **WHEN** the pull request is open but GitHub will not merge it yet
- **THEN** nothing is recorded and the issue is not labelled `fx: merged`

#### Scenario: A transient refusal
- **WHEN** GitHub refuses the merge, with any wording, while the pull request's `mergeStateStatus` is `UNKNOWN`, and later accepts it
- **THEN** factory merges without being run again, shows no error, and records the merge

#### Scenario: A refusal that does not go away
- **WHEN** GitHub refuses every attempt while the pull request reads `CLEAN`
- **THEN** factory stops after the last wait, shows the error with the status `CLEAN`, leaves the change ready to merge, and `fx merge 12` can be run again

#### Scenario: A refusal while the pull request is still a draft
- **WHEN** GitHub refuses the merge while the pull request reads `DRAFT`, and later accepts it
- **THEN** factory merges without being run again and shows no error

#### Scenario: Blocked
- **WHEN** GitHub refuses the merge and the pull request is `BLOCKED`
- **THEN** factory stops at once, saying it needs reviews or required checks, without a retry

#### Scenario: The base moved
- **WHEN** GitHub refuses the merge and the pull request is `BEHIND` or `DIRTY`
- **THEN** factory fetches, rebases, checks, pushes and merges again once, and a conflict goes back to a builder as a rebase conflict does

#### Scenario: A network error
- **WHEN** `gh pr merge` fails with a timeout and then succeeds
- **THEN** factory retries and merges

#### Scenario: A refusal a retry cannot fix
- **WHEN** `gh pr merge` fails because `gh` is signed out
- **THEN** the error is shown at once without a retry

### Requirement: The local base catches up

After the merge, factory SHALL try to bring the local base branch up to date with `origin`: by fast-forwarding the person's checkout when it is on the base, otherwise by updating the branch alone. It SHALL NOT overwrite the person's edits or diverged commits, and a failure here SHALL NOT fail the merge.

#### Scenario: Checkout elsewhere
- **WHEN** the checkout is on another branch
- **THEN** the local base branch moves to the merged commit and the checkout is untouched

#### Scenario: Uncommitted edits in the way
- **WHEN** the checkout is on the base with an uncommitted edit to a file the change touches
- **THEN** the edit is untouched, the merge stays recorded, and factory says to pull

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

### Requirement: Open the pull request from a confirmation

`Approve?`, the checkpoint `Go on?` and `Merge?` SHALL offer `[o]pen` as the second choice, after yes, when the change has a pull request. Choosing it SHALL open the pull request in the person's default browser with `gh`, then ask the same question again, without changing the change's state or recording an event. When the change has no pull request, the choice SHALL NOT be offered. When `gh` fails, fx SHALL say so and ask again. `fx init`'s `Merge?` SHALL NOT offer it.

#### Scenario: Open, then answer
- **WHEN** fx asks `Merge?` for a change with a pull request and the person answers `o`, then `l`
- **THEN** `gh pr view <url> --web` runs, `Merge?` is asked a second time, and the second answer is taken

#### Scenario: Offered at every pull request confirmation
- **WHEN** fx asks `Approve?` or `Go on?` for a change with a pull request
- **THEN** the prompt lists `[o]pen` right after `[y]es`

#### Scenario: No pull request
- **WHEN** fx asks a confirmation for a change with no pull request
- **THEN** the prompt does not list `[o]pen`

#### Scenario: Unattended
- **WHEN** `FACTORY_YES` is set
- **THEN** the first choice, yes, is taken and no browser opens

### Requirement: A failed archive is a failed check

When archiving the change's proposal fails during `fx merge`, factory SHALL record a failed check named `archive` carrying the tail of openspec's output, and SHALL NOT abort with an error. The change then goes back to a builder like any other failed check, and the next `fx merge` retries the archive. A failed archive SHALL leave the change's files as they were.

#### Scenario: The delta drifted from the base
- **WHEN** the checks pass and `openspec archive` refuses because the base changed a requirement the change's spec delta modifies
- **THEN** the log has a checked event that failed on `archive` with the tail of openspec's output, and `fx merge` does not abort with an error

#### Scenario: A builder fixes the delta
- **WHEN** the change has a failed `archive` check
- **THEN** `fx go` gives openspec's output to a builder as a fix attempt, and the next `fx merge` archives again

### Requirement: Open repeats the Approve question

Choosing `[o]pen` at `Approve?` SHALL open the pull request and ask `Approve?` again with its original choices, recording no event.

#### Scenario: Open, then answer at Approve?
- **WHEN** fx asks `Approve?` for a change with a pull request and the person answers `o`, then `l`
- **THEN** `gh pr view <url> --web` runs once, `Approve?` is asked a second time, the second answer is taken and no event is recorded

### Requirement: The merge is logged before it starts

Choosing merge, at the **Merge?** prompt, with `fx merge N` or in the UI, SHALL log `merge_started` before the fetch and rebase. A merge interrupted after that SHALL be carried on by `fx merge N`, `fx go N` or the UI's Merge, which SHALL run the merge without asking **Merge?** again.

#### Scenario: Merging in the UI
- **WHEN** the person chooses Merge in the UI
- **THEN** `merge_started` is logged before the rebase begins

#### Scenario: A merge was interrupted
- **WHEN** a change has `merge_started` and no `merged`, and nothing holds its lock
- **THEN** `fx merge N` lands it without the prompt

### Requirement: Merging without a prompt

`fx merge <n> --yes` SHALL answer `Merge?` with yes after the rebase, checks and verify, using the shown commit message. It SHALL NOT choose `open`, `edit message` or `revise`.

#### Scenario: Yes
- **WHEN** #12 is ready and an agent runs `fx merge 12 --yes` with stdin not a terminal
- **THEN** fx lands the change with its commit message
