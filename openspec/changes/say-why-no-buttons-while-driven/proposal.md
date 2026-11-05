## Why

When a change stops to ask, approve or merge while another process holds it (an `fx go` waiting at its prompt, `run.driven` true), the agent panel and the workspace show the stop but no buttons. It looks broken until that process lets go.

## What Changes

- While `run.driven` and `run.stop` are both set, the agent panel shows a muted line where its buttons would be, and the workspace footer shows the same line where its main action would be: "Waiting for an answer in the terminal (fx go)".
- A driven run with no stop shows no line. A run that is not driven is unchanged.
- Display only: the lock and who may answer are untouched.

## Impact

- `ui/src/components/AgentPanel.tsx` (`Actions`), `ui/src/components/Workspace.tsx` (footer), and their tests.
- Spec: `ui`.
