## Why

When the final `openspec archive` in `fx merge` fails because the change's spec delta drifted from main, `fx merge` aborts and the person edits the delta by hand. Main changed a requirement the delta modifies, the rebase never conflicted on the delta file, and `openspec validate --strict` cannot see it. A builder can fix this from openspec's message, so it should get the chance, as it does for any failed check.

## What Changes

- A failed archive in `fx merge` is recorded as a failed check named `archive`, with the tail of openspec's output, and `fx merge` returns to `fx go` instead of aborting. `fx go` hands the output to a builder, and the next `fx merge` retries the archive.
- The goal for the conflict-resolving builder gains one sentence telling it to refresh a change's spec delta when main changed the same spec.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `merge`: a failed archive is a failed check; the conflict-resolving builder is told about stale spec deltas.

## Impact

- `src/merge.rs`: the archive step and the conflict goal text.
- `src/drive.rs`: the check output limit is shared with `merge.rs`.
- No change to `src/change.rs`: a failed check named `archive` already becomes a fix step.
