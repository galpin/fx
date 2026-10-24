## Why

The docs say proposing adds a ledger line with the change's estimate, so estimate and cost can be compared. No code does it: the estimate is printed at approval and then lost. Without it there is nothing to learn a better prediction from.

## What Changes

- When a proposal is recorded and the project has an estimate, factory appends one estimate line to `~/.factory/costs.jsonl`: time, project, issue, and the low and high figures in US dollars.
- The estimate is also stored on the `Proposed` event, so the ledger stays rebuildable from the event log.
- With fewer than five merged changes there is no estimate, so no line is written.
- Every reader of the ledger skips estimate lines. The per-issue cost in `fx issues`, `spent`, the estimate calculation and the UI see the same figures as before.
- The ledger spec and `docs/concepts.md` describe the line's fields.

Out of scope: feeding recorded estimates back into the calculation, estimates borrowed from other projects, and changes proposed before this lands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `event-log`: the cost ledger also holds estimate lines, which are not spending.

## Impact

- `src/log.rs`: estimate line type, ledger reader that skips it, `Proposed` gains an optional estimate, one append method that writes event and line together.
- `src/drive.rs`: compute the estimate when appending `Proposed`.
- `docs/concepts.md`, `openspec/specs/event-log/spec.md` (via archive).
- Tests in `src/log.rs` and `tests/change.rs`.
- An older `fx` binary reading a ledger with estimate lines fails on them ("fix or remove that line"). Only the in-repo readers are covered.
