## Why

Explore opens only on an issue that is already a parent, and an issue becomes one only when triage or the proposer says "explore this". Someone who knows a feature is big has to file an issue and wait for a bot to call it too big. Planning should start with the conversation, and the parent should be what the conversation produces.

## What Changes

- `POST /api/explore` starts a session with no issue, keyed `d1`, `d2`, … in the same map; `/api/explore/{key}/…` mirrors `/api/issues/{n}/explore/…`. The session's state gains `key`, `title` and `number`.
- The explorer proposes the parent's title with a new action `set_title { title }`. `roles/explorer.md` gets a no-issue variant that says so and asks for a title once the idea is clear.
- The first File and triage creates the parent (title, body from `parent::render`, label `fx: parent`) and then files the drafts as before. With no drafts it creates only the parent. The session then lives under the parent's number and is an ordinary parent session.
- A session closed with no parent creates nothing on GitHub. Its attempt and cost go to the ledger with issue 0, the convention `fx init` already uses; the transcript moves from the draft key to the parent on creation.
- The Issues view gets an Explore button beside New issue, and the add bar gets an "Explore '…'" row. The workspace header shows the proposed title or "New exploration", and closing an unfiled exploration asks "Discard this exploration?".
- `docs/concepts.md`, `docs/design/README.md` and the changelog describe starting from scratch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `explore`: `set_title`, sessions without an issue, creating the parent on first filing, the ledger entry for an unfiled exploration.
- `ui`: starting from the Issues view and the add bar, the header title, switching routes when the parent appears, the discard dialog.

## Impact

- `src/explore.rs` (keys, `set_title`, create-then-file, ledger and transcript), `src/api.rs` (routes), `src/ui.rs` (the session map's key type), `roles/explorer.md`, `src/project.rs` (transcript by name).
- `ui/src/App.tsx`, `ui/src/components/{Explore,Issues,AddBar}.tsx`, `ui/src/lib/explore.ts`, `ui/src/lib/fixtures.ts`.
- `tests/fixtures/costs.jsonl` and `events.jsonl` gain an issue-0 explore line; the existing readers already take `issue: 0`.
- Out of scope: turning an existing ordinary issue into a parent by choice; showing unfiled explorations anywhere but the open workspace.
