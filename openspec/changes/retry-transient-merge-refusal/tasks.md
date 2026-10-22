## 1. Fake gh

- [x] 1.1 In `examples/fake_gh.rs`, add `FAKE_GH_FLAKY_MERGE=<n>` (first `n` `pr merge` calls fail with `GraphQL: Pull Request is not mergeable (mergePullRequest)`, counted in the store) and `FAKE_GH_STUCK_MERGE` (every call fails with it)

## 2. Retry

- [x] 2.1 In `merge_pull` in `src/gh.rs`, retry the `gh pr merge` call up to 3 times, 2 seconds apart (`FX_MERGE_RETRY_WAIT_MS` overrides the wait), only when the error contains `is not mergeable (mergePullRequest)`
- [x] 2.2 Test in `tests/change.rs`: one flaky refusal, then the change is recorded as merged
- [x] 2.3 Test: a stuck refusal ends after the retries, change still ready to merge
- [x] 2.4 Test: the existing `FAKE_GH_REFUSE_MERGE` refusal is not retried (one `pr merge` call)

## 3. Check

- [x] 3.1 `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`
