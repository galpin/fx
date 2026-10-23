## Why

Reviewing a change before merging it means reading its diff. The Changes tab shows the change's worktree diff as `fx diff` prints it, file by file, following the builder as it works.

## What Changes

- `GET /api/runs/:n/diff`: the unified diff of the live change against the merge base of its base branch, as `fx diff` runs it, plus the path of the changed file written most recently, which the tab follows.
- The Changes tab: the file list (status letter, name, folder, counts), the chosen file's hunks with line numbers and the diff colours from the tokens, following the most recently written file until the person picks one. The workspace header shows the change summary: files, added and removed.
- The diff refetches on events; while an attempt is open it also refetches every few seconds, since the builder edits between events.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the diff route, the Changes tab and the change summary.

## Impact

- `src/api.rs`: the diff route, sharing `drive::live_worktree` with `fx diff`; `src/project.rs`: `transcripts`.
- `ui/src/components/Changes.tsx`; `Workspace.tsx` mounts it and shows the summary; `parse-diff` parses the unified diff on the page.
- `tests/ui.rs`: the route on a worktree with a commit and an uncommitted edit.

## Design references

`docs/design/README.md`: Tokens (`--diff-add`, `--diff-del` and their foregrounds), Colour rules (red only in diffs), Type (mono for paths), Layout reference (Workspace). Inventory: W4, W7.

## Fidelity

Matches the prototype: the file list's three columns and status letter, the sticky path, hunk headers on the muted fill, the four-column line grid with old and new numbers and the sign, the diff tints, the header summary. Adapted: the diff is real, so the status letter comes from the diff (new, deleted, renamed, modified) and untracked files do not show, as with `fx diff`. There is no Follow agent switch: the tab always follows the changed file whose modification time is latest, since the log does not record what a bot touched, and a pick holds until the next write. Compare against: the Changes tab with a few files, Latte and Mocha.

## Simplicity

Left out: syntax colouring, side-by-side view, collapsing hunks, untracked files, comments on lines.
