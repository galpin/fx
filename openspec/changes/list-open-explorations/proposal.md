## Why

Open Explore sessions can't be listed, and the only way out of the Explore dialog is Close, which discards the session. A person who wants to look at the backlog mid-exploration loses their drafts, or can't find the session again after a refresh.

## What Changes

- `GET /api/explore` returns one summary per open session: `key`, `number`, `title`, `busy`, `drafts` (unfiled Next drafts) and `usd`.
- The Issues view's right-hand panel gets an Exploring section with a row per open session, loaded from that route, so a refresh finds them again.
- A row opens that session's Explore dialog.
- The dialog gets a Hide control. Hide, Esc and a click on the scrim close the dialog and keep the session. Close stays the discard, with its existing confirmation.
- `docs/design/README.md` describes Hide and the Exploring rows.

## Capabilities

### Modified Capabilities

- `explore`: the explore API lists open sessions.
- `ui`: the Exploring section, and Hide, Esc and scrim in the Explore dialog.

## Impact

- `src/explore.rs`, `src/api.rs`: a summary per session and the list route.
- `ui/src/App.tsx`, `ui/src/components/Explore.tsx`, a new Exploring section beside `Running`, and `ui/src/lib/explore.ts` for the summary type.
- `docs/design/README.md`, `CHANGELOG.md`.
- Tests: `tests/ui.rs`, `Explore.test.tsx`, and a test for the section's rows.
