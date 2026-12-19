## Context

`merge()` refuses unless the latest fx review's commit is the pull request's head. It then archives any OpenSpec proposal, commits `chore(spec): archive <names>`, pushes, and calls `gh pr merge`. A refusal from GitHub after the push leaves the archive commit on top of the reviewed one.

## Goals / Non-Goals

**Goals:**
- A second `fx:merge` after GitHub refuses merges the reviewed change without a new review.

**Non-Goals:**
- Retrying `gh pr merge` within the same run. GitHub's refusal was transient, but how long to wait is a guess, and a second run by the person does the same job once the check above lets it.
- Proving an archive commit is exactly what `openspec archive` would write.

## Decisions

**An archive commit is recognised by its shape, not by who wrote it.** fx has no record of the commits it pushed, and a record in the worktree's git folder would be lost if the person retried from elsewhere. So a commit after the reviewed one counts as fx's when it has one parent, its subject starts `chore(spec): archive `, and every file it changes is under `openspec/`. The reviewed commit must be an ancestor of the head, and every commit between them must pass.

**What this lets through unreviewed.** Someone could hand-write a commit of that shape and change specs or proposals without a review. It can't change code, docs outside `openspec/`, or the plugin, so what merges unreviewed is limited to specification text. That is the trade-off the person is asked to accept.

**The refusal says to retry.** When `gh pr merge` fails after fx pushed an archive commit, the error says GitHub may still be checking the push and to run `fx:merge` again.

## Risks / Trade-offs

- Spec-only edits disguised as archive commits merge unreviewed. → Limited to `openspec/`; accepted.
- A merge commit from `main` after the review is still refused. → It isn't fx's, so a new review is right.
