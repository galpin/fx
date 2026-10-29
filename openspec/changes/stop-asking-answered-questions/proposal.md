## Why

In the ui, a needs-info issue keeps showing its question form after the answers are posted, and after a reload. `GET /api/issues` takes the questions from the newest `Triaged` event, and posting answers adds only a GitHub comment, so nothing the list reads changes. The terminal flow triages again after the answers, which replaces the questions; the ui should do the same without being asked (#137).

## What Changes

- After the page posts answers successfully, it triages the issue at once, as the Triage action does. The new verdict replaces the questions: if it is still needs info the form shows the new questions, otherwise the form is gone.
- While that triage runs, the reader shows that triage is running and no question form.
- If posting the answers fails, no triage runs and the form stays.
- A changelog line under Fixed.

## Impact

- Spec: `ui` (Answer needs-info questions).
- Code: `ui/src/App.tsx`, `ui/src/components/Issues.tsx`, their tests, `CHANGELOG.md`. The server routes are unchanged.
