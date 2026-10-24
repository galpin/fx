## Why

The Terminal tab runs one command at a time and shows what it printed when it ends, so `vim`, `less`, `cargo test` as it runs, tab completion and colours do not work. meks gives each change a real shell in its worktree through xterm.js and a pseudo-terminal; this change does the same, with the same xterm.js version.

## What Changes

- `src/shell.rs`: one login shell per change (`$SHELL -l`, `TERM=xterm-256color`) on a pseudo-terminal from `portable-pty`, started in the worktree, keeping the last 256 KiB it printed. It outlives the tab and ends with the server.
- `POST /api/runs/:n/shell` opens the shell unless one still runs and returns the worktree path; `GET /api/runs/:n/shell` (token in the query, for EventSource) streams what it printed so far, then each chunk as a `data` event, then one `exited` event; `POST /api/runs/:n/shell/input` `{data}` writes to it; `POST /api/runs/:n/shell/resize` `{cols, rows}` resizes it.
- The Terminal tab: xterm.js (`@xterm/xterm` 6.0.0, `@xterm/addon-fit` 0.11.0, the versions meks uses) on the code surface, fitted to the tab, themed from the tokens in both themes, the worktree path in the header. When the shell ends, the header says so with a New shell button.
- `POST /api/runs/:n/exec` and the scrollback Terminal are removed.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the shell routes and the Terminal tab.

## Impact

- `Cargo.toml`: `portable-pty` pinned. `ui/package.json`: `@xterm/xterm`, `@xterm/addon-fit` pinned.
- `src/shell.rs` new; `src/ui.rs`: the shell stream and shutdown; `src/api.rs`: the three routes.
- `ui/src/components/Terminal.tsx` rewritten; `Workspace.tsx` passes the run number only.
- `tests/ui.rs`: a shell round trip over the stream; the server under test runs `/bin/sh`.

## Design references

`docs/design/README.md`: Tokens (`--code`, `--code-foreground`, `--muted-foreground`, `--border`), Type (mono), Layout reference (Workspace). Inventory: W5.

## Fidelity

Matches the prototype: the code surface, the header with the worktree path, the mono face at 12px. Adapted: the prototype's own prompt line and log are replaced by xterm.js, since a real shell draws its own prompt; the prototype's pause button is still out, since bots have no per-change cancel. Compare against: the Terminal tab with a prompt, after `exit`, Latte and Mocha.

## Simplicity

Left out: more than one shell per change, closing a shell from the page, reconnecting after the server restarts, pause.
