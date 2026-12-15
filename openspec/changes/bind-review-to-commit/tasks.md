## 1. Record the commit at dispatch

- [ ] 1.1 In `review()`, write the worktree's head to `fx-review-sha` in the worktree's git folder before starting a reviewer and before sending to an idle one; leave it alone when a review is in flight
- [ ] 1.2 Name the commit in `review_prompt()`
- [ ] 1.3 Tests: the file holds A after a new dispatch, B after an idle reviewer is reused, and still A when the reviewer is working

## 2. Record and judge the verdict

- [ ] 2.1 In `reviewed()`, read the recorded commit for the marker; refuse when there is none
- [ ] 2.2 When the worktree's head differs, post the review, say the change has moved on, and return before the ready, label and message steps
- [ ] 2.3 Dispatch a review in the existing tests and helpers that hand one in
- [ ] 2.4 Regression test: dispatch at A, move the worktree and the fake pull request's head to B, hand in clean; the marker names A, the pull request stays a draft, the issue isn't `ready to merge`, the change agent's inbox is empty, and `fx merge` refuses; then a review dispatched at B and handed in clean takes the ready-to-merge path and merges
- [ ] 2.5 Test: stale findings leave the labels alone and send the change agent nothing
- [ ] 2.6 Test: `reviewed` with no recorded commit is refused

## 3. Instructions and docs

- [ ] 3.1 `reviewing.md`: review `git diff <base>...<commit>` for the commit the message names, the same in "Reviewing again", and one line on what fx does with a stale review
- [ ] 3.2 `CHANGELOG.md`: a line under Fixed; check `README.md` and `tests/sandbox/README.md` for anything this contradicts
- [ ] 3.3 Run the tests, shellcheck and `claude plugin validate`, then the sandbox run of a review end to end
