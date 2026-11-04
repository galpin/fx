## 1. Retry on any non-final status

- [ ] 1.1 In `squash_merge` (src/gh.rs), replace the `_ => return Err(err)` arm so that any status other than `BLOCKED`, `BEHIND` or `DIRTY` waits and retries.
- [ ] 1.2 When retries run out, add the last `mergeable` and `mergeStateStatus` read to the returned error.
- [ ] 1.3 Add tests in tests/change.rs using `FAKE_GH_STATES`: `DRAFT,CLEAN` merges after a retry; a status that never settles stops after the last wait and the error names the status.
