## 1. Read the pull request's state

- [ ] 1.1 Add `mergeable` and `mergeStateStatus` to `Pull` and `PULL_FIELDS` in `src/gh.rs`; add them to the fake `gh`'s `pr view` output, from per-read knobs (`FAKE_GH_STATES`, a comma list returned one per read, the last repeating), and a knob that fails `pr merge` with a given message (network, auth, "Base branch was modified")
- [ ] 1.2 Test: the fake returns `UNKNOWN` then `CLEAN`; the merge refusal's wording is unlike the old string; the change merges and `pr merge` ran twice

## 2. Decide from the state

- [ ] 2.1 Replace `MERGE_RETRIES` and `TRANSIENT_MERGE_REFUSAL` with the backoff (base × 1, 2, 4, 8, 15; `FX_MERGE_RETRY_WAIT_MS` as base), the once-only `out::waiting` line, and the stderr classifier; `squash_merge` takes the PR number and repo
- [ ] 2.2 `merge_pull` returns `Merge::{Done, Behind, Conflict}`; `BLOCKED`, unlisted states and permanent errors are errors naming the cause
- [ ] 2.3 Tests: `BLOCKED` makes one `pr merge` call and names reviews or checks; a network error retries; an auth error makes one call; a stuck `CLEAN` refusal makes six calls; update the two tests that expect 4 and the old wording

## 3. Go back through `land`

- [ ] 3.1 In `src/merge.rs`, split `land` into `land_from_fetch(message, rerun_allowed)`; on `Behind` or `Conflict` rerun once without a second `MergeStarted`, then bail with the url and `fx merge N`
- [ ] 3.2 Tests: `BEHIND` then success fetches and rebases twice and merges; `BEHIND` twice fails with the rerun spent

## 4. Docs

- [ ] 4.1 Add a `Fixed` line to `CHANGELOG.md` ending `(#162)`; check README and `docs/` for the old retry description
