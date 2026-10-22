## Why

`fx merge` often fails with `GraphQL: Pull Request is not mergeable (mergePullRequest)`, and running it again usually works. GitHub computes mergeability in the background, so right after a push or a draft-to-ready change it can refuse a merge that a moment later it accepts. People should not have to rerun the command by hand.

## What Changes

- `fx merge` retries the squash-merge when `gh` fails with `Pull Request is not mergeable (mergePullRequest)`: up to 3 more attempts, 2 seconds apart.
- Any other failure, including the policy and out-of-date refusals that read `Pull request is not mergeable: ...`, is not retried and is shown at once.
- After the last retry the error is shown as it is today, the change stays ready to merge, and `fx merge <n>` can be run again.
- No other `gh` call is retried.

## Impact

- Spec: `merge` (Merged only once the pull request has merged).
- Code: `src/gh.rs` (`merge_pull`), `examples/fake_gh.rs`, `tests/change.rs`.
