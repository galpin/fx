## Why

The page shows where each change waits but cannot act. Approving a proposal, answering the lead, going on past a checkpoint and merging are the decisions factory leaves to the person; the panel is where they happen in the UI.

## What Changes

- `POST /api/runs/:n/decide` with a JSON body `{ action, notes?, answer?, message? }`: `approve`, `revise`, `drop`, `go_on`, `answer`, `message` and `merge`. Each records what the CLI prompt would have recorded, then the server drives the change on; `merge` lands it as `fx merge` does. The route refuses an action the change's stop does not allow.
- The agent panel on the Agents view: 360px at the right, with a 56px header row holding the issue link, the open-workspace button and close. Below it come the title, the status with its dot, the five-stage bar and the latest message (the proposal's summary, the lead's question or the last attempt's summary). Then the stop's actions: Approve, Revise and Drop at a proposal; Go on and Revise at a checkpoint; the question's options and a free answer at a question; Merge, Edit message and Revise when ready. Revise and the free answer take text inline.
- The workspace shell: the panel morphs into a workspace that fills the floor, with the shared header geometry (issue link, title, status, approve-or-merge when ready, back to panel, close) and the tabs Spec, Changes and Terminal as empty placeholders that later changes fill. `E` opens and closes the workspace, `Esc` closes the top layer, and closing plays each opening in reverse.
- Selecting a swarm or a Running row on the Agents view opens the panel; Open in Agents from the reader does the same.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the decide route, the agent panel, the workspace shell and its keys.

## Impact

- `src/drive.rs`: `Decision` and `decide`, which records each decision through the same `Steps` methods the prompts use and, for `merge`, calls `Steps::land`; `land` and `mark_pull` become `pub(crate)`.
- `src/ui.rs`: request bodies read for `POST`; `Driver::run` for a merge on a drive thread.
- `src/api.rs`: the decide route.
- `ui/src`: `AgentPanel.tsx`, `Workspace.tsx`, keys `E` and `Esc`, selection wiring.
- `tests/ui.rs`: approve through the route takes the scripted change into the build; a refused action.

## Design references

`docs/design/README.md`: Layout reference (Agent panel, Workspace), Motion (Spatial for the morph and dismiss), Colour rules (primary fill for the main action only), Glossary, Keymap (`E`, `Esc`). Inventory: W1, W2, W6, W8, A7.

## Fidelity

Matches the prototype: the panel's width, header row, title size, status line, stage bar, message bubble, the morph through a clip-path inset from the panel's rectangle to the full floor and back, the workspace header's geometry and tab strip, the back-to-panel and close buttons. Adapted: the message bubble holds factory's data, not chat. The actions are factory's stops, so Approve (with Revise and Drop) appears at a proposal and Merge at the merge stop, where the prototype had one "Approve and merge". The question shows the lead's options, the recommended one marked, and a free answer. Compare against: the panel open on a needs-you swarm, the morph mid-way, the workspace header, Latte and Mocha.

## Simplicity

Left out: the tabs' content (`add-ui-workspace-*`), chat, request changes, pause, editing the commit message in an editor (an inline field instead), and showing the estimate (it needs five merged changes; the CLI prints it).
