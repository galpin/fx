## Why

Approving from the maximized Workspace leaves it open, so the person has to collapse it by hand. Merge already collapses it.

## What Changes

- Clicking Approve in the Workspace header sends the approval and collapses the Workspace at once, as the collapse button does, without waiting for the approval to finish.
- Answer, Go on, Resume and Merge are unchanged.

## Impact

- `ui/src/components/Workspace.tsx`: the header action handler calls `onCollapse()` once after `onDecide` for Approve.
- `ui/src/components/Workspace.test.tsx`: a test for Approve.
- Spec: `ui`.
