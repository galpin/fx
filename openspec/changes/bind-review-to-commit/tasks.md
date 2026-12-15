## 1. Record the commit at dispatch

- [x] 1.1 In `review()`, write the worktree's head to `fx-review-sha` in the worktree's git folder before starting a reviewer and before sending to an idle one; leave it alone when a review is in flight
- [x] 1.2 Name the commit in `review_prompt()`
- [x] 1.3 Tests: the file holds A after a new dispatch, B after an idle reviewer is reused, and still A when the reviewer is working

## 2. Record and judge the verdict

- [x] 2.1 In `reviewed()`, read the recorded commit for the marker; refuse when there is none
- [x] 2.2 When the worktree's head differs, post the review, say the change has moved on, and return before the ready, label and message steps
- [x] 2.3 Dispatch a review in the existing tests and helpers that hand one in
- [x] 2.4 Regression test: dispatch at A, move the worktree and the fake pull request's head to B, hand in clean; the marker names A, the pull request stays a draft, the issue isn't `ready to merge`, the change agent's inbox is empty, and `fx merge` refuses; then a review dispatched at B and handed in clean takes the ready-to-merge path and merges
- [x] 2.5 Test: stale findings leave the labels alone and send the change agent nothing
- [x] 2.6 Test: `reviewed` with no recorded commit is refused

- [x] 2.7 `reviewed` takes the reviewer's commit as a fourth argument, refuses one that doesn't exist, and treats a verdict as stale unless that commit, the record and the head agree; test a second dispatch outside herdr while the first review is in flight

- [x] 2.8 Write the marker only when the commit handed in is the recorded one; test a hand-in of `HEAD` after the change moved

## 3. Instructions and docs

- [x] 3.1 `reviewing.md`: review `git diff <base>...<commit>` for the commit the message names, the same in "Reviewing again", and one line on what fx does with a stale review
- [x] 3.2 `CHANGELOG.md`: a line under Fixed; check `README.md` and `tests/sandbox/README.md` for anything this contradicts
- [x] 3.3 Run the tests, shellcheck and `claude plugin validate`
