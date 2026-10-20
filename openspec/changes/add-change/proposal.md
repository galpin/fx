## Why

Shaping and building are the core of factory: an issue becomes an approved design, and a bot builds it under checks and review that it cannot skip.

## What Changes

- `fx shape <n>`: queue, make the change's branch and worktree, the shaper's OpenSpec proposal, the estimate, overlaps, and the approval prompt, which `--skip-approval` skips so the person's first stop is the merge.
- `fx build <n>`: carry a change on from where it stands: build, checks with fix steps, verify, checkpoint, review, fixes, checks again, message, and the merge prompt.
- `fx build <n> --yolo`: a change with no triage, proposal or approval.
- The lead, called only when something goes wrong, choosing one tool from those the change's state allows, within a trouble budget of six.
- `fx drop <n>`.

## Capabilities

### New Capabilities
- `change`: the life of a change from shaping to ready, and dropping it.

### Modified Capabilities

None.

## Impact

Most of factory's code. `fx merge` follows in its own change; until then the merge prompt says to run `fx merge`.
