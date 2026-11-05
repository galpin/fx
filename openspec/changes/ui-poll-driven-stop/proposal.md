## Why

When a change stops to ask, approve or merge, the page reloads while the process still holds the change, so it sees `driven: true` and the agent panel hides its buttons. The process then lets go without sending an event, and the page keeps the stale `driven: true` until the 60 second timer, a window focus or a refresh (seen on #223).

## What Changes

- In `ui/src/App.tsx`, while any run is `driven` and has a `stop`, the page reloads every 3 seconds instead of every 60. When no run is, it goes back to 60 seconds.
- No server change.

## Impact

- Code: `ui/src/App.tsx`, `ui/src/App.test.tsx`.
- Spec: `ui`.
