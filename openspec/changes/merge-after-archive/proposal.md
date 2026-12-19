## Why

`fx:merge` pushes its `chore(spec): archive <change>` commit before it asks GitHub to merge. If GitHub refuses, for instance because it hasn't yet worked out mergeability after that push, running `fx:merge` again refuses: the clean review is of the commit before the archive. The person then has to choose between another review and `--skip-checks`, though the only new commit is fx's own (#323).

## What Changes

- `fx:merge` accepts a clean review of commit A when the pull request's head is A, as now, or when every commit after A is an archive commit: a commit with one parent, whose subject starts `chore(spec): archive `, and that changes only files under `openspec/`.
- Running `fx:merge` again after GitHub refused then merges without a new review. The archive step already finds nothing left to archive, so it goes straight to the merge.
- When GitHub refuses a merge after fx pushed an archive commit, the error says to run `fx:merge` again.

## Capabilities

### New Capabilities

None.

### Modified Capabilities
- `review-binding`: a clean review also lets `fx:merge` merge a head whose only later commits are archive commits.

## Impact

- `plugin/scripts/fx.sh`: `merge()`'s review check, and its message when GitHub refuses.
- `tests/fx.test.sh`: tests for the retry, and for refusing other commits after the review.
- `CHANGELOG.md`: a line under Fixed.
