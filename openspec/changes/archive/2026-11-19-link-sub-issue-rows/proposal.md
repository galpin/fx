## Why

The Sub-issues card on a parent lists each sub-issue as plain text. To read one, a person has to go back to the backlog and find it. The reporter chose that a row opens the sub-issue inside fx ui.

## What Changes

- Each row of the Sub-issues card in a parent's reader becomes a keyboard-focusable link that selects that sub-issue in the Issues view. The row keeps its layout.
- A sub-issue that is not in the backlog (a merged one, which is closed) has no row to select, so its row stays plain text. Later lines have no issue number and stay plain text.
- No server change.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the reader of a parent links its sub-issue rows.

## Impact

- `ui/src/components/Parent.tsx`, `ui/src/components/Issues.tsx`, `ui/src/components/Issues.test.tsx`.
