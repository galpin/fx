## Why

What a bot did is in its transcript. The Terminal tab shows the change's transcripts as they grow, so the person can watch an attempt without opening the file.

## What Changes

- `GET /api/runs/:n/transcript`: every transcript of the change's issue, oldest attempt first, each cut to its last 64 KiB.
- The Terminal tab: the transcripts on the code surface in the mono face, each under its name, scrolled to the end as new text arrives; refetched on events and every few seconds while the run is driven.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the transcript route and the Terminal tab.

## Impact

- `src/api.rs`: the transcript route, reading `Project::transcript`'s directory.
- `ui/src/components/Terminal.tsx`; `Workspace.tsx` mounts it.
- `tests/ui.rs`: the route.

## Design references

`docs/design/README.md`: Tokens (`--code`, `--code-foreground`), Type (mono), Layout reference (Workspace). Inventory: W5 (read-only).

## Fidelity

Matches the prototype: the code surface, the mono face at 12px with the prototype's line height, the log region that follows its end. Adapted: read-only, with no prompt line, no pause and no shell, since bots run as ACP sessions and a shell would need a PTY; the content is factory's transcripts (prompts, the bot's text, tool calls and their output). Compare against: the Terminal tab on a running change, Latte and Mocha.

## Simplicity

Left out: an interactive shell, pause, ANSI colours, search.
