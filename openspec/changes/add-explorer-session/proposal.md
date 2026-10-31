## Why

Explore (#140) needs a bot that talks a big issue through with the person and keeps a breakdown of sub-issues. This is its engine: the role, the way it changes the breakdown, a long-lived session per parent and the API the chat (#149) will call. No UI.

## What Changes

- Add the `explorer` role (`roles/explorer.md`, read-only, standard tier) with `Role::Explorer` and `Stage::Explore`.
- The explorer ends each reply with one fenced json block of actions (`add_issue`, `remove_issue`, `move_issue`, `edit_issue`, `set_outline`). fx applies them in order to the session's breakdown; a missing or malformed block, or a forbidden action, applies nothing for that part and is reported in the next prompt.
- One session per parent, held by the `Driver` on its own thread over `acp::converse`. Closing ends it and discards unfiled drafts. When it ends, one explore attempt and its cost are written to the ledger.
- Starting Explore refuses an issue with a live change; otherwise it relabels the issue `fx: parent` and rewrites its body into the explore format.
- Routes under `/api/issues/{n}/explore`: start, state, send a message, close.
- `acp::converse` exposes the title of the tool the agent is running, for the state's `activity`.

Not here: any UI (#149), filing drafts, exploring a parent again and the rules for filed sub-issues (#150), docs (#151).

## Capabilities

### New Capabilities
- `explore`: the explorer's actions, its session, starting Explore on an issue and the API.

### Modified Capabilities
- `bots`: the explorer role, and its reply, which is chat text plus actions rather than a report.

## Impact

- `roles/explorer.md`, `src/roles.rs`, `src/report.rs`, `src/bot.rs` (attempt ledger writing shared with `run`), `src/acp.rs` (activity hook), new `src/explore.rs`, `src/ui.rs` (`Driver` holds sessions), `src/api.rs`, `tests/ui.rs`.
- `fx roles` and `fx costs` show the new role and stage.
- CHANGELOG `Unreleased`, Added.
