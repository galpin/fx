## Why

Approving a proposal means reading it. The workspace's Spec tab shows the change's OpenSpec folder as the shaper wrote it, so the person can approve from the page without opening the worktree.

## What Changes

- `GET /api/runs/:n/spec` returns the proposal's name and every file under the change's `openspec/changes/<proposal>/` in its worktree, as text.
- The Spec tab lists the change's documents: proposal, design, tasks and each spec delta. Beside `tasks.md` it shows the tasks done of the total. The chosen document renders as Markdown, with each task checkbox shown as done or to do.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the spec route and the Spec tab.

## Impact

- `src/api.rs`: the spec route.
- `ui/src/components/Spec.tsx`; `Workspace.tsx` mounts it.
- `tests/ui.rs`: the route on the scripted change.

## Design references

`docs/design/README.md`: Layout reference (Workspace), Type (mono for paths). Inventory: W3.

## Fidelity

Matches the prototype: the document list at the left with mono names and meta at the right, the sticky path header, the article width and type sizes, task rows with a checkbox and number. Adapted: documents are the real files, rendered as Markdown, rather than the prototype's block model; scenarios keep their Markdown shape. Compare against: the Spec tab on the proposal and on tasks, Latte and Mocha.

## Simplicity

Left out: editing the proposal from the page, diffing the proposal against the base, and showing the estimate.
