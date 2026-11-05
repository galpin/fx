## Decisions

- `inBacklog` is removed; the Backlog is `issues` itself. `inQueue` stays and still feeds the Queue list, so a queued row's place is its index in that list plus one, the same number the reader gets. `App.tsx` selects `issues[0]` by default.
- A row's status comes from the issue's run (`runs.find` by number, as the Reader already does). With a live run: `dot(run)` and `needsYou(run) ? 'needs you' : stateOf(run)`, matching the Running list except that "needs you" replaces its longer wording. A live issue whose run has not loaded yet shows no status until it does.
- The status sits on the row's meta line beside author and age, so the row keeps its height; the dot is the same 8px `size-2` dot as in Running.
