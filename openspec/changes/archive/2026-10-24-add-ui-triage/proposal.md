## Why

In the page the only way to get a triage verdict is to queue the issue, which also starts its change once the verdict is ready. A person who wants to read the verdict first and then decide has no way to do that, though `fx triage <n>` does exactly it.

## What Changes

- `POST /api/issues/:n/triage` runs the same triage as `fx triage <n>` on one issue and answers when it ends. It refuses an issue with a live change, with the CLI's message. It does not label the issue queued and starts no change.
- The reader shows a Triage action next to Queue on an issue with no live change. While triage runs the reader shows that it is running and the issue cannot be queued or triaged again. When it ends the page refetches the issues, and a failure shows in the page's error line.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the triage route and the reader's Triage action.

## Impact

- `src/api.rs`: the route.
- `ui/src/App.tsx`, `ui/src/components/Issues.tsx`: the action and its running state.
- `ui/src/stories/`: the reader's Triage and Triaging states, if the gallery lists the reader's states.
- `tests/ui.rs`: the route writes the verdict without queuing; the route refuses a live change.

## Design references

`docs/design/README.md`: Layout reference (Issues view: reader header actions), Colour rules (outline button for a secondary action; the signal colour stays for Needs you), Motion (calm, no looping animation under reduced motion).

## Fidelity

Adapted from the prototype: it has no Triage action. The control reuses the outline Button of Remove from queue, and the running state is a muted line with a dot, as Queued and Running are. Compare against: the reader of a backlog issue, of a triaging issue and of an issue whose triage failed, Latte and Mocha.

## Simplicity

Left out: triaging every issue at once, answering a needs-info question, a Start it now prompt (the person uses Queue), showing the verdict's questions or notes beyond the labels and comment GitHub already holds, a keyboard shortcut, and a running state that survives a page reload.
