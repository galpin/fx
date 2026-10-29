## Why

In the ui, a needs-info issue keeps showing its question form after the answers are posted, and after a reload. `GET /api/issues` takes the questions from the newest `Triaged` event for as long as the issue is in needs info, and posting answers adds only a GitHub comment, so nothing the list reads changes. The terminal flow avoids this by triaging again after the answers, which replaces the questions (#137).

## What Changes

- `GET /api/issues` returns an issue's questions only while the latest verdict still matches the issue: the same check that marks an issue `stale`. A comment or edit made after that verdict, such as the answers comment, makes the questions come back empty.
- The reader drops the form once the list reloads after a submit. The person triages again with the existing Triage action to get a new verdict. Answering still changes no label or verdict.
- A changelog line under Fixed.

## Impact

- Spec: `ui` (Answer needs-info questions).
- Code: `src/api.rs`, `src/issues.rs` (share the stale check), `tests/ui.rs`, `CHANGELOG.md`.
- The page needs no change if `act` already reloads the list after a POST; the tasks check this.
