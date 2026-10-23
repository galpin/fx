## MODIFIED Requirements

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
