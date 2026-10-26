## Why

`fx issues` and `fx ui` sort open issues by standing, then oldest first, so the newest issue lands at the top or bottom depending on its group. `fx issues --closed` and `fx triage --all` use two more orders. One rule everywhere is easier to read: issue number descending, newest first, ignoring standing.

## What Changes

- Open issues in `fx issues`, bare `fx` and `fx ui` are one flat list by issue number descending. Standing stays on each row for display and the needs-you highlight, but no longer sorts.
- `fx issues --closed` lists by issue number descending, not most recently closed first.
- `fx triage --all` works through untriaged issues by issue number descending, not ascending.
- `fx triage <n>...` keeps the order given.

## Impact

- Specs: `cli` (new open-list order requirement, closed order), `triage` (`--all` order).
- Code: `src/issues.rs`, `src/api.rs`, and tests that assert the old order.
