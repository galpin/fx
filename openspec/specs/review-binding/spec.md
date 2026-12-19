# review-binding Specification

## Purpose
Ties each review to the one commit it was asked to review, so that a verdict can only mark that commit ready to merge.

## Requirements

### Requirement: A review is of the commit recorded when it is dispatched

`fx:review` SHALL record the worktree's head as the review's commit when it starts a reviewer and when it sends an idle reviewer the change again, and SHALL name that commit to the reviewer. It SHALL NOT change the record when it finds a review already in flight.

#### Scenario: New reviewer
- **WHEN** the person or the change agent runs `fx:review` on a change whose worktree is at commit A
- **THEN** fx records A as the review's commit, and the reviewer's first message names A

#### Scenario: Idle reviewer reused
- **WHEN** the reviewer has handed in a review of A, the worktree is now at B, and `fx:review` runs again
- **THEN** fx records B as the review's commit and sends the reviewer B

#### Scenario: Review in flight
- **WHEN** the reviewer is still working on A, the worktree is now at B, and `fx:review` runs again
- **THEN** fx says the change is already being reviewed, and the recorded commit stays A

### Requirement: A verdict is recorded against the review's commit

`fx.sh reviewed` SHALL take the commit the reviewer was given, and SHALL mark the review it posts on the pull request with that commit, whatever the worktree's head is, when it is the recorded commit. When it is not, fx SHALL post the review without the marker `fx:merge` reads. It SHALL refuse, posting nothing, when no commit was recorded or when the commit handed in doesn't exist.

#### Scenario: The change moved during the review
- **WHEN** a review was dispatched at A, the worktree and the pull request's head move to B, and the reviewer hands in its verdict
- **THEN** the review's marker on the pull request names A

#### Scenario: No review was dispatched
- **WHEN** `fx.sh reviewed` runs for a change `fx:review` never dispatched a review of
- **THEN** fx refuses and says to run `fx:review`

### Requirement: A stale verdict changes nothing

A verdict SHALL count only when the commit handed in is the recorded commit and the worktree's head, as it is handed in. Otherwise fx SHALL post the review and stop: it SHALL NOT mark the pull request ready, change the issue's labels, or message the change agent, and it SHALL say that the change has moved on and how to review the new commit.

#### Scenario: Stale clean verdict
- **WHEN** a clean verdict for A is handed in while the worktree and the pull request's head are at B
- **THEN** the pull request stays a draft, the issue is not labelled `ready to merge`, the change agent gets no message, and `fx:merge` refuses until B is reviewed

#### Scenario: A later review was dispatched meanwhile
- **WHEN** a review was dispatched at A, another was dispatched at B while the first was in flight, and the first reviewer hands in a clean verdict for A
- **THEN** the review is posted without a marker, and nothing else changes: B is not marked ready and `fx:merge` refuses until B is reviewed

#### Scenario: The reviewer hands in a commit fx didn't send
- **WHEN** a review was dispatched at A, the worktree moves to B, and the reviewer hands in a clean verdict naming `HEAD` or B
- **THEN** the review is posted without a marker, B is not marked ready, and `fx:merge` refuses until B is reviewed

#### Scenario: Stale findings
- **WHEN** a verdict with findings for A is handed in while the worktree is at B
- **THEN** the review is posted, the issue's labels stay as they were, and the change agent is not told to act on it

#### Scenario: Current clean verdict
- **WHEN** a review is dispatched at B and its clean verdict is handed in while the worktree is still at B
- **THEN** fx marks the pull request ready, labels the issue `ready to merge`, tells the change agent, and `fx:merge` accepts the review

### Requirement: fx:merge accepts fx's own archive commits after the reviewed commit

`fx:merge` SHALL accept a clean review of commit A when the pull request's head is A, or when A is an ancestor of the head and every commit after it has one parent, a subject starting `chore(spec): archive `, and changes only files under `openspec/`. Otherwise it SHALL refuse and say to run `fx:review` again. When GitHub refuses a merge after fx pushed an archive commit, fx SHALL say to run `fx:merge` again.

#### Scenario: GitHub refused the merge after the archive was pushed
- **WHEN** a clean review is of A, `fx:merge` archives the proposal as commit B on top of A and pushes it, and GitHub refuses the merge
- **THEN** fx says to run `fx:merge` again, and running it again merges the change without a new review

#### Scenario: Another commit after the review
- **WHEN** a clean review is of A, and a commit after A changes a file outside `openspec/` or isn't an archive commit
- **THEN** `fx:merge` refuses and says to run `fx:review` again
