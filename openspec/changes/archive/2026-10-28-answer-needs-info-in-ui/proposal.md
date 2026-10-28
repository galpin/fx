## Why

When triage ends in needs info, the person in the UI has to read the questions on GitHub and type every answer (#111). The UI can show the questions with their options and post the picks.

## What Changes

- `GET /api/issues` gives each row `questions`: the questions of the issue's latest triage verdict while it is needs info, otherwise empty.
- `POST /api/issues/:n/answers` takes `answers`, one string per question, and posts them as one unsigned comment in the same form `fx triage` posts in the terminal. The comment-building moves from `main.rs` into `triage.rs` so both share it.
- The issue reader shows the questions of a needs-info issue. Each option is a radio choice with the recommended one marked and preselected; an open question has a text box. One Submit posts the answers. The label and verdict stay until the person triages again.
- Out of scope: changing what triage asks, re-triaging on submit, and the terminal flow.

## Impact

- Code: `src/triage.rs`, `src/main.rs`, `src/api.rs`, `ui/src/lib/issues.ts`, `ui/src/components/Issues.tsx`, `ui/src/App.tsx`, fixtures and a gallery story.
- Specs: `triage`, `ui`.
