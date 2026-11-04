## Why

`fx merge 189` stopped on `GraphQL: Pull Request is not mergeable` for PR #190, which GitHub merged fine afterwards. The error had no "needs reviews or required checks" prefix, so it was not `BLOCKED`, `BEHIND` or `DIRTY`. `squash_merge` (src/gh.rs) retries only on `UNKNOWN`, `CLEAN`, `UNSTABLE` and `HAS_HOOKS`, and any other status (for example `DRAFT`, which GitHub can still report just after `gh pr ready`, or a value GitHub adds later) returns the error at once.

## What Changes

- A refused merge whose pull request reads any status other than `BLOCKED`, `BEHIND` or `DIRTY` is waited on and retried within the existing backoff, rather than stopping at once.
- When the retries run out or a refusal is not retried, the error names the `mergeable` and `mergeStateStatus` last read, so a repeat shows which state GitHub was in.

## Impact

- `src/gh.rs`: `squash_merge`.
- `openspec/specs/merge`: the retry requirement.
- `tests/change.rs`: tests for the new cases.
