## Why

After Create in the Issues composer the reader keeps showing whatever was selected before, or the first backlog issue, so the person has to find the new issue and pick it (#97).

## What Changes

- Creating an issue selects it: the composer closes, the new issue is highlighted in the backlog and the reader shows it.
- A failed create is unchanged: the composer stays open with the typed title and description.
- The "Creating an issue" scenarios in the UI spec describe the new behaviour.

## Impact

- Page only: `ui/src/lib/issues.ts`, `ui/src/App.tsx`. The create route already answers `{ number }`; no server change.
- Out of scope: composer look and keys, queuing or triaging the new issue.
