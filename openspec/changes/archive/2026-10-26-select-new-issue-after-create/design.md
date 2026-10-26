## Decisions

- `useIssues` gains `create(fields)`, built on `write`, that keeps the `number` from the POST response and resolves to it, or `null` when the write failed. `write` still reloads before it resolves, so the new issue is already in `issues` when it is selected and the reader never shows a missing issue.
- `App` passes `onCreate` as `create` then `setPicked(number)`, resolving to whether it worked. `Issues.tsx` already closes the composer on `true`, so it does not change.
- A new issue has no run and is not queued, so it is in the backlog. The ordinary `picked` selection highlights it.
