## Context

`review()` starts the reviewer in the change's own worktree and records nothing. `reviewed()` runs `git rev-parse HEAD` there at hand-in and writes the result into `<!-- fx:review verdict=… sha=… -->`. `merge()` compares that SHA with the pull request's head and trusts it. Nothing stops the change agent committing while a review is in flight, for instance when the person chats with it (#313).

## Goals / Non-Goals

**Goals:**
- The marker names the commit the reviewer was sent.
- A verdict for a commit the change has left can't advance the change or prompt the change agent.

**Non-Goals:**
- A separate checkout for the reviewer.
- Stopping the change agent from committing during a review (#313).
- Any change to `merge()`.

## Decisions

**fx keeps the commit in a file, `fx-review-sha`, in the worktree's git folder.** `review()` writes it on both dispatch paths (new reviewer, idle reviewer reused); `reviewed()` reads it. This is where `fx-review-prompt.md` already goes: never committed, one per worktree, removed with the worktree. The alternative, the reviewer passing the SHA back as an argument to `reviewed`, can be mistyped or left as `HEAD`, and changes the command's shape.

**Stale means the worktree's head differs from the recorded commit at hand-in.** The reviewer works in the change's worktree, so its checks (pass 1) and file reads see whatever is checked out. No separate checkout is needed to make the review one of commit A: a verdict only counts when the head is still A as it is handed in, and a branch that only moves forward and is still at A was at A throughout. Once the head moves, the review may have read a mix of A and B, and it is discarded either way. `reviewing.md` also switches to `git diff <base>...<commit>` so the diff is right even then, and the posted history is honest. The worktree's head is compared, not the pull request's: `merge()` already compares the marker with the pull request's head.

**A stale verdict is posted, then nothing.** The issue asks that it may be kept for history. It becomes the pull request's latest fx review, so `merge()` refuses with "has commits since its last review" (clean) or "found things to change" (findings); both end at `fx:review` again. fx prints the reason to the reviewer and doesn't message the change agent, so a stale verdict can't restart the loop (#313).

**No recorded commit is a refusal.** Falling back to the head would keep the hole open for any path that skips `review()`. The cost is that a reviewer started by an older fx can't hand in until `fx:review` runs again.

**The record is left in place after hand-in.** A second hand-in without a new dispatch then compares against the old commit and is stale if the change moved.

## Risks / Trade-offs

- A commit made and then undone during a review (head back at A) passes as current. → The tree is A again, so only checks that ran in between could be off; accepted.
- Uncommitted edits by the change agent during a review aren't detected at hand-in. → `review()` and `merge()` already refuse a dirty worktree; not widened here.
- Tests that call `fx reviewed` without `fx review` must dispatch first. → Small edits to the fixture's helpers.
