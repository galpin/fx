## Why

fx prints an estimate after proposing but never records it, so nobody can measure how wrong estimates are. Today's estimate, half to one and a half times the median cost of the last ten merged changes, is the baseline any better cost model has to beat. Its errors need to be on record from now on.

Issue #32 calls the event `Shaped`. It has since been renamed `Proposed`, and this proposal uses the new name.

## What Changes

- The `proposed` event carries the estimate: `low`, `high` and the method, `median of last 10 merged`. When there is no estimate yet, it carries an explicit record of that instead.
- factory works the estimate out once, before it appends the event. The approval prompt and the `--skip-approval` summary print the recorded estimate, so the printed and recorded numbers cannot differ.
- A `proposed` or `shaped` event written before this change has no estimate field and still loads. It means "not recorded", which is different from a recorded "no estimate yet". For such a change the estimate line is left out.
- `docs/concepts.md` stops saying that proposing adds a cost ledger line. It says the estimate is on the `proposed` event.
- Not changed: how the estimate is computed, the cost ledger format, and any reporting on estimate errors.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `event-log`: the `proposed` event records the estimate or its absence, and older events without the field still load.
- `change`: the estimate shown at approval is the one recorded at proposing.

## Impact

- `src/log.rs`: an `Estimate` type and an optional field on `Event::Proposed`.
- `src/drive.rs`: compute the estimate before appending the event, and print from the change.
- `src/change.rs`: the change holds the estimate it folds from the event, and the test helper is updated.
- `docs/concepts.md`: the Cost section.
