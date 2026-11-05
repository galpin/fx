## Why

`fx go <n> --yolo` is the only way to start a yolo change. `fx ui` can only queue, and `Driver::start` always calls `drive::go` with yolo off. The `started` event already carries `yolo`, but nothing in `ui/src` reads it, so a yolo change looks like any other although `docs/concepts.md` says the UI marks it wherever it shows.

## What Changes

- `POST /api/issues/:n/yolo` starts the issue as a yolo change through `Driver::run`, calling `drive::go(ctx, n, false, true, false)`. It refuses an issue with a live change, as `fx go --yolo` does, and a parent issue, as the queue route does.
- `GET /api/issues` rows and `GET /api/runs` rows carry `yolo`, read from the `started` event of the current change.
- Issues: the reader shows a Yolo button beside Queue and Triage for an issue with no live change. Issue rows and the reader mark a yolo change.
- Running, the agent panel and the workspace header mark a yolo change.
- The activity feed's `started` line reads "started (yolo)" when the event says so.
- Checks, verify, review and the merge are untouched.

## Impact

- `src/api.rs`, `src/ui.rs` (route, `yolo` on rows); `ui/src` (Issues, Running, AgentPanel, Workspace, events, types, fixtures); `tests/ui.rs`; `tests/fixtures/events.jsonl` (a yolo `started` line); `CHANGELOG.md`.
- No change to the CLI, the event log's shape or `fx go --yolo`.
