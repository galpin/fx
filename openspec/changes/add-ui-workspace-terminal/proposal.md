## Why

A person reviewing a change wants to run commands in its worktree: run the tests, read a file, check `git status`. The Terminal tab is a shell prompt in the change's worktree.

## What Changes

- `POST /api/runs/:n/exec` `{command}`: runs the command with `sh -c` in the live change's worktree, with no stdin, and returns its stdout, stderr and exit code once it ends, each cut at 1 MiB; a command writing past the cap is killed.
- `GET /api/runs` carries each run's `worktree` path, with the home directory as `~`.
- The Terminal tab: the worktree path and a ready/running status in the header, a scrollback of commands and their output on the code surface, a prompt line; Enter runs, up and down walk the history, `clear` or Ctrl-L clears.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the exec route and the Terminal tab.

## Impact

- `src/api.rs`: the exec route; `worktree` on each run.
- `ui/src/components/Terminal.tsx`; `Workspace.tsx` mounts it.
- `tests/ui.rs`: the route.

## Design references

`docs/design/README.md`: Tokens (`--code`, `--code-foreground`), Type (mono), Layout reference (Workspace). Inventory: W5.

## Fidelity

Matches the prototype: the code surface, the header with the worktree path and status, the mono face at 12px with the prototype's line height, the log region that follows its end, the `❯` prompt line and its keys. Adapted: no pause button, since bots run as ACP sessions with no per-change cancel; the agent's own lines are not interleaved, since the person's commands are the point. Compare against: the Terminal tab after a command, Latte and Mocha.

## Simplicity

Left out: a PTY, streaming output, cancelling a running command, ANSI colours, pause.
