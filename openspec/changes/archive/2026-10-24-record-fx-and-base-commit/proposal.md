## Why

Prompts and bundled skills ship inside the `fx` binary, so a change to fx can move cost as much as a harder issue does. A cost model cannot tell the two apart, because real use records no fx version. Evals already do (`evals/results.tsv`). `Started` also records only the base branch name, which moves, so a change's starting point is not pinned.

## What Changes

- A `build.rs` sets a compile-time `FX_COMMIT`: `git rev-parse --short HEAD`, with `-dirty` appended when `git status --porcelain` is not empty, the same string `examples/eval.rs` records. It falls back to `CARGO_PKG_VERSION` when there is no `.git` or no `git`. No new dependency.
- `AttemptEnded` and every `costs.jsonl` line gain an `fx` field holding that value. The ledger copies it from the event, so it stays rebuildable from the log.
- `Started` gains `base_sha`: the commit the worktree was made from, taken before the worktree is created.
- Lines written before this change still load. A missing `fx` or `base_sha` reads as empty.
- The event-log spec, `docs/concepts.md` and the README describe the new fields.

Not changed: how `examples/eval.rs` records its commit, any other event, and any use of the new fields in estimates or reports.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `event-log`: the cost ledger and the attempt and start events carry the fx build and the base commit.

## Impact

- `build.rs` (new), `src/log.rs`, `src/bot.rs`, `src/drive.rs`, and `Started` literals in tests in `src/change.rs`.
- `openspec/specs/event-log/spec.md` (by archive), `docs/concepts.md`, `README.md`.
