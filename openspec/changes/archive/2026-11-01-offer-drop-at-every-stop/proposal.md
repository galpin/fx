## Why

The agent panel offers Drop only at Failed and Approve. At Merge, a checkpoint, a waiting question, or a change with no stop, a person has to go back to the terminal for `fx drop`, though `decide` already drops a change at any of them (#152).

## What Changes

- The agent panel offers Drop on every live change that is not being driven: at Failed, Approve, Merge, checkpoint stops, `ask`, and when the change has no stop.
- Drop keeps its inline "Throw this change away?" confirm, and confirming posts `drop` to `decide`.
- The UI spec lists the stops that offer Drop.

No change to `fx drop`, the decide route or drop semantics. A driven change holds its lock and keeps showing no choices.

## Impact

- `ui/src/components/AgentPanel.tsx`, `ui/src/components/AgentPanel.test.tsx`
- `openspec/specs/ui/spec.md`, `CHANGELOG.md`
