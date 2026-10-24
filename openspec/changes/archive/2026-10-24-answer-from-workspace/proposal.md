## Why

The expanded workspace shows "Has a question" but offers no way to answer it, and no Resume for a stopped run. The person must collapse back to the agent panel to act. Both views already post to the same server routes, so the gap is only in the page.

## What Changes

- At a question, the change's main action is Answer, in the agent panel and the workspace header, as Approve and Merge are at their stops.
- The workspace gains a Question tab, first and selected, while the change waits at a question. It shows the question, the options with the recommended one chosen, a box to answer in the person's own words, and one Answer button. The tab goes away once the question is answered.
- In the agent panel, Answer opens the workspace on the Question tab. The panel no longer has its own answer form.
- A run that stopped with no question and has not failed shows a Resume action in the workspace header, as the panel does.
- Page tests cover answering and resuming through the page. The test setup gains a DOM.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the workspace answers a question in a Question tab and resumes a stopped run.

## Impact

- `ui/src/components/AgentPanel.tsx`: `mainAction` gains Answer; `Ask` becomes the Question tab's form; the panel's Answer opens the workspace.
- `ui/src/components/Workspace.tsx`: the Question tab and the Resume action.
- `ui/package.json`, `ui/package-lock.json`: dev-only DOM and testing-library packages, pinned exactly.
- `ui/src/components/Workspace.test.tsx`, `ui/src/components/AgentPanel.test.tsx`: new.
- `ui/src/stories/Panels.stories.tsx`: the workspace at a question.
- `docs/design/README.md`: the workspace's tabs and the panel's action.
- No server change: `decide` with `answer` and `resume` already work.

## Design references

`docs/design/README.md`: Colour rules (primary fill, selection), Layout reference (Agent panel, Workspace). Options use the selection treatment; the reader's centred 680px column holds the form.

## Simplicity

Left out: earlier questions and answers on the change. The run carries only the open question, and showing past ones needs them read from the event log. Also left out: a control for a run that is still driven and quiet, which neither view has and the report does not ask for.
