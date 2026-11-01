## Why

`fx merge` retries `gh pr merge` only when the error contains `is not mergeable (mergePullRequest)`, three times, two seconds apart. After a push GitHub may still be recomputing the pull request and refuse with other words, such as `Base branch was modified`. The merge then stops on the first try, and the message wrongly tells the person to satisfy reviews or checks (#162).

## What Changes

- When `gh pr merge` fails with a GraphQL message, fx reads the pull request's `mergeable` and `mergeStateStatus` and decides from them, not from the wording: `UNKNOWN`, `CLEAN`, `UNSTABLE` and `HAS_HOOKS` wait and retry; `BLOCKED` stops naming reviews or required checks; `BEHIND` and `DIRTY` go back through `land` from the fetch, once.
- A `gh` failure with no GraphQL message (timeout, reset connection, HTTP 5xx) waits and retries without reading the state. Any other failure stops at once with the error, as today.
- Waits back off 2, 4, 8, 16 and 30 seconds (about a minute, six attempts). `FX_MERGE_RETRY_WAIT_MS` sets the base wait, so 0 makes every wait 0. fx prints `waiting for GitHub to finish checking #N…` once.
- **BREAKING (internal):** `TRANSIENT_MERGE_REFUSAL` and `MERGE_RETRIES` go away.

## Impact

- `src/gh.rs`, `src/merge.rs`, `examples/fake_gh.rs`, `tests/change.rs`, `CHANGELOG.md`.
- Spec: `merge`, requirement "Merged only once the pull request has merged".
- Not touched: #161 (logging a refusal after all retries) builds on this and is separate.
