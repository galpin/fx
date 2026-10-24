## Why

The expanded workspace shows "Has a question" but offers no way to answer it, and no Resume for a stopped run. The person must collapse back to the agent panel to act. Both views already post to the same server routes, so the gap is only in the workspace.

## What Changes

- At a question, the workspace shows the question's options with the recommended one marked, and a box to answer in the person's own words. Choosing or sending records the answer and the change carries on.
- A run that stopped with no question and has not failed shows a Resume action in the workspace header, as the panel does.
- The workspace reuses the panel's answer form instead of copying it.
- Page tests cover answering and resuming through the page. The test setup gains a DOM.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the workspace answers a question and resumes a stopped run.

## Impact

- `ui/src/components/AgentPanel.tsx`: the question form becomes an exported component the panel keeps using.
- `ui/src/components/Workspace.tsx`: shows the form and the Resume action.
- `ui/package.json`, `ui/package-lock.json`: dev-only DOM and testing-library packages, pinned exactly.
- `ui/src/components/Workspace.test.tsx`: new.
- No server change: `decide` with `answer` and `resume` already work.

## Design references

`docs/design/README.md`: Layout reference (Workspace). Reuses the panel's option buttons and text field as they are.

## Simplicity

Left out: a control for a run that is still driven and quiet, which neither view has and the report does not ask for.
