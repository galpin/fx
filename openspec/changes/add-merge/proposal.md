## Why

A ready change has to land as one Conventional Commit on the person's branch, with its proposal archived, without touching their own edits or pushing.

## What Changes

- `fx merge <n>`: rebase, checks and verify again, the message prompt with editing, one squashed commit with the archived proposal, fast-forward or ref update, cleanup, and `fx: merged`.

## Capabilities

### New Capabilities
- `merge`: how a ready change lands.

### Modified Capabilities

None.

## Impact

Completes the loop started by `fx shape` and `fx build`; the merge prompt there now carries on into `fx merge`.
