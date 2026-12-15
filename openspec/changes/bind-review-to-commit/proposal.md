## Why

`fx.sh reviewed` stamps a review with the worktree's head at the moment it is handed in, not with the commit the reviewer was sent. When the change moves on during a review, a clean verdict for the old commit is recorded against the new one, marks it `ready to merge`, and passes the merge check, which trusts that stamp (#319).

## What Changes

- `fx:review` records the worktree's head as the review's commit when it starts a reviewer, and again each time it sends an idle reviewer a new commit. The record is a file in the worktree's own git folder, which fx writes and the reviewer never passes back.
- The reviewer's first message names that commit, and `reviewing.md` has it review `git diff <base>...<commit>`, not `...HEAD`.
- `fx.sh reviewed` takes the commit the reviewer was given as a fourth argument, and marks the review with it, not the worktree's head. A review of a commit other than the recorded one is posted without the marker `fx:merge` reads.
- A verdict counts only when that commit is the recorded one and is still the worktree's head. Otherwise it is stale: fx posts it for history with its own commit, and stops. It doesn't mark the pull request ready, change the issue's labels, or message the change agent, for a clean verdict or for findings. It tells the reviewer the change has moved on and that `fx:review` will review the new commit.
- `fx.sh reviewed` refuses when no commit was recorded, and says to run `fx:review`.
- `fx:merge` is unchanged. Its check, a clean review whose commit is the pull request's head, now holds because the marker names the commit that was reviewed.

## Capabilities

### New Capabilities
- `review-binding`: which commit a review is of, how its verdict is recorded against that commit, and what a verdict for a commit the change has left behind does.

### Modified Capabilities

None.

## Impact

- `plugin/scripts/fx.sh`: `review` records the commit and names it in the prompt; `reviewed` reads it and handles a stale verdict.
- `plugin/skills/review/references/reviewing.md`: review the named commit; what happens to a stale review.
- `tests/fx.test.sh`: the regression tests the issue asks for, and `fx review` before `fx reviewed` in the tests that hand a review in.
- `CHANGELOG.md`, and `README.md` if it describes the marker.
- A reviewer started by an older fx has no recorded commit, so its hand-in is refused until `fx:review` runs again.
