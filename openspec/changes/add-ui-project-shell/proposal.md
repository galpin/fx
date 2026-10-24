## Why

The Terminal tab is a shell only inside a change's worktree, so the UI has nowhere to run `fx issues`, `git pull` or `just check` against the project. For that a person leaves for a terminal window. One shell in the project checkout, open from every view, closes that gap.

## What Changes

- `/api/shell`, `/api/shell/input` and `/api/shell/resize` behave like the routes under `/api/runs/:n/shell`, with the project root as the working directory. `POST /api/shell` returns the path, home shown as `~`.
- One session lives as long as `fx ui`. Opening attaches to it, closing detaches, and it replays recent output to a second open.
- A header toggle and the shortcut `Ctrl` + `` ` `` open the Terminal as a modal card like the agent panel, centred over the floor at the size of the open workspace on every view, without moving or resizing the view.
- The header toggle shows a dot when the shell printed output the person has not seen. Opening the drawer clears it.
- The `Terminal` component takes the route instead of a run number, so the drawer and the Terminal tab share it. The Terminal tab behaves as before.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the project shell routes and the Terminal drawer.

## Impact

- `src/shell.rs`: a fixed key for the project's session and a clearer error for it.
- `src/api.rs`: three routes. `src/ui.rs`: the stream accepts `/api/shell`.
- `ui/src/components/Terminal.tsx`, `Workspace.tsx`, `Header.tsx`, `App.tsx`, `lib/keys.ts`; `docs/design/README.md` Keymap and Layout reference.
- `tests/ui.rs` and `src/shell.rs` tests. No new dependency.

## Design references

`docs/design/README.md`: Keymap, Layout reference (Header, Workspace), Tokens (`--code`). Header toggle follows the Activity toggle's icon button and its badge.

## Fidelity

Adapted: no prototype shows a project terminal. The drawer reuses the Terminal tab's surface, header and New shell button. Compare against: the drawer on Issues, Agents and an open workspace, closed and open, with the dot shown, in Latte and Mocha.

## Simplicity

Left out: several top-level shells, running a chosen `fx` command from a button, keeping the session across `fx ui` restarts, a drag handle to resize the drawer.
