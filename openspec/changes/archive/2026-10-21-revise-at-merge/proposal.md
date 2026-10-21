## Why

Once a change is reviewed, `Merge?` offers only yes, edit message and later, so the person cannot send feedback to the builders. A revision there would also land unreviewed under the old commit message, because the fold only resets `verified` and `checkpointed`.

## What Changes

- `Merge?` offers `revise` as well, and it reuses `revise()` from the approval prompt.
- A `Revised` event after approval also clears `reviewed` and the commit message in the fold, so the change is verified, reviewed and given a fresh message before `Next::Merge`.
- README describes the new choice and what it causes.

Not changed: the setup `Merge?` in `src/init.rs`, and how `revise()` asks for or records notes.

## Capabilities

### Modified Capabilities
- `merge`: the `Merge?` prompt offers `revise`.
- `change`: a revision after approval sends the change through verify, review and the message again.

## Impact

`src/merge.rs`, `src/change.rs`, `tests/change.rs`, `README.md`. Revisions made at the checkpoint also now clear `reviewed` and the message; nothing is reviewed or messaged by then, so this changes nothing for them.
