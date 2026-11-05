## Why

In the Issues view an issue leaves the Backlog list as soon as it is queued or its change starts, so tasks seem to disappear while they are being worked on.

## What Changes

- The Backlog list holds every open issue, in the same order as now; the header count is the number of open issues.
- A queued issue's row shows its place in the queue ("queued 2") in muted text.
- A running issue's row shows its dot and stage the way the Running list does: the Teal working dot and the stage ("building"), or the signal dot and "needs you".
- The Running and Queue lists are unchanged.
- The glossary's Backlog entry in `docs/design/README.md` is updated.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the Issues view's Backlog list.

## Impact

`ui/src/lib/issues.ts`, `ui/src/components/Issues.tsx`, `ui/src/components/Issues.test.tsx`, `docs/design/README.md`. `ui/src/App.tsx` keeps working unchanged: its default selection becomes the first open issue.
