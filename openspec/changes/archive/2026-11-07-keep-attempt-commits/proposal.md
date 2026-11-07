## Why

`drop` and `merge` delete a change's branch, so the states a bot produced (the build before review fixed it, a dropped change) are lost. The log holds `base_sha` and the squash commit only. Keeping each attempt's commit lets those states be replayed for evals.

## What Changes

- When an attempt ends for propose, build or fix and it produced a commit, its `attempt_ended` event records `head`, the commit's SHA.
- Each such commit is pinned with the local ref `refs/fx/<n>/<attempt>`. Nothing is pushed.
- A new setting `keepAttempts`, default `true`. When `false`, no `head` is recorded and no ref is made.
- An older `attempt_ended` without `head` loads, and `head` reads as empty.
- `costs.jsonl` is unchanged.

## Impact

- Specs: `event-log`, `settings`.
- Code: `src/bot.rs`, `src/drive.rs`, `src/log.rs`, `src/settings.rs`; docs: `docs/concepts.md`, `CHANGELOG.md`.
- Out of scope: `fx export` and `fx undrop`.
