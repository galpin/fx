## Why

A parent (#145) is invisible in `fx ui` today: it shows as an ordinary backlog row, and its sub-issues sit beside it with nothing linking them. The person cannot see how an explored feature is going. This is #147, step three of #140 (Explore).

## What Changes

- `GET /api/issues` adds `parent` to each open issue labelled `fx: parent` (sub-issues with state and phase, Later lines, outline, status, cost) and `partOf` to each open sub-issue of a listed parent. One `gh api` call per parent.
- The backlog stays a flat list: a sub-issue row says "part of #N" and a parent row shows `merged/total`.
- The reader shows a parent's chip, segmented bar, status line with cost, Outcome and Decided cards, sub-issues and Later lines. Its **Explore** button is disabled ("Coming soon") until #149.
- Running and Queue rows of a sub-issue read "part of #N". Needs you and the floor are unchanged.

## Impact

- Code: `src/api.rs`, `ui/src/lib/issues.ts`, `ui/src/lib/fixtures.ts`, `ui/src/components/Issues.tsx`, `ui/src/components/Running.tsx`, `ui/src/App.tsx`, stories and tests.
- Spec: `ui` gains requirements; `GET /api/issues` rows grow two fields.
- `CHANGELOG.md`: one Added line.
