## Decisions

- **What is transient.** The `gh` error text is the only signal. The GraphQL form `Pull Request is not mergeable (mergePullRequest)` is what GitHub returns while it is still working out mergeability. Branch protection and out-of-date branches come back with other text (`Pull request is not mergeable: <reason>`), so matching on `is not mergeable (mergePullRequest)` retries only the first kind.
- **Where.** In `merge_pull` in `src/gh.rs`, around the `gh pr merge` call only, not the read-back `gh pr view`. The caller in `src/merge.rs` is unchanged and sees the last error if all attempts fail.
- **How many, how long.** 3 retries (4 attempts), 2 seconds apart: about 6 seconds in the worst case, enough for GitHub to settle, short enough to stop waiting on a refusal that is not going away. Constants, not options.
- **Tests.** Waiting 6 seconds in a test is slow, so the wait reads `FX_MERGE_RETRY_WAIT_MS` when set. It is for tests and is not documented as a user option.
- **Fake gh.** `FAKE_GH_FLAKY_MERGE=<n>` makes the first `n` `pr merge` calls fail with the GraphQL text, counting calls in the fake's store file. `FAKE_GH_STUCK_MERGE` fails every call with it.
