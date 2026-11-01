## Context

`land` (`src/merge.rs`) rebases, checks, force-pushes, then `Gh::merge_pull` calls `squash_merge`, which retries only on one string. `Pull` has no mergeability fields, and `gh()` returns a flat `bail!` string.

## Decisions

- **Classify by stderr.** A failure whose message contains `GraphQL:` is a refusal, so read the state. A failure with no `GraphQL:` that is not an auth, not-found or permission error is a network or server error: retry. The classifier retries when stderr has no `GraphQL:` and matches a short list (`timeout`, `timed out`, `connection`, `HTTP 5`, `EOF`); anything else is permanent. A list of known-transient signs fails closed.
- **`merge_pull` returns an outcome**, `Merge::Done(Pull)`, `Merge::Behind`, `Merge::Conflict`; `BLOCKED` and permanent errors are `Err`. `squash_merge` takes the PR number and repo to read the state.
- **`DIRTY` re-runs `land` like `BEHIND`.** The local rebase just succeeded, so `DIRTY` means the base moved since the fetch. A second pass from the fetch rebases again and, if the conflict is real, takes the existing conflict path (builder resolves it), which needs a rebase left in progress that only `land`'s own rebase provides.
- **One rerun.** `land` becomes `land_from_fetch(message, rerun_allowed)`; the public `land` calls it with `true`. A second `Behind` or `Conflict` bails with the PR url and `fx merge N`. The rerun must not log `MergeStarted` again.
- **Unlisted states** (`DRAFT` and any new value) are treated as permanent: stop with the state named.
- **Backoff** is base × `[1, 2, 4, 8, 15]`, base 2s, overridden by `FX_MERGE_RETRY_WAIT_MS`. After the last wait, one final attempt; if it still fails, return that error.
- **Waiting line** is printed once per merge through `out::waiting`, before the first sleep.
