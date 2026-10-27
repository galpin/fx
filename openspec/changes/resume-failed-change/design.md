## Context

Two things end a change as failed: the lead's `give_up` (`Led`) and a proposal that still fails validation after its retries (`Event::Failed`). Both fold to `Next::Failed`. `drive` labels the issue `fx: failed` and bails with `fx drop N`.

## Decisions

- **Fold tells the two failures apart by `approved`.** `give_up` is a lead tool and the lead runs only after approval, so a `Resumed` while not approved is a proposal failure. It pushes the notes onto `revisions` and sets `Next::Propose`, as `Revised` does. Otherwise it pushes the notes onto `change.notes`, sets `Next::Lead { trouble: notes }` and resets the lead's call count and the check-fix count to 0. The trouble then carries through later `waive_finding` and `answer` calls.
- **Propose retries unchanged.** The retry count counts `Revised` events starting with `INVALID`; a resume's notes do not, so no new budget is invented.
- **Labels need no new code.** The normal build and propose steps already set `fx: building` and `fx: proposing`; a test confirms it.
- **The prompt lives in the CLI path of `fx go`, not in `drive`.** `go_all` and the UI's `driver.start` also reach `drive`, and must never block on a terminal. Without `out::can_ask()` the existing bail stays. `[o]pen` prints the worktree path (there is no open-worktree command); `[d]rop` reuses the drop path; `[l]ater` exits quietly.
- **Server:** `decide` accepts `resume` with `notes` only at `Next::Failed`, appends `Resumed`, then the route starts the change like other decisions.
- `describe` gets a `Resumed` line for the lead's context and the UI's activity feed.
