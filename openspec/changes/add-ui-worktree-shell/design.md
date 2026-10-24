## Context

See proposal.md. The server is `tiny_http`, one thread per request, with Server-Sent Events already used for the event log; the page already takes the token from the query for EventSource. meks (`~/r/meks`) runs the same design on Node: `node-pty` on the server, `@xterm/xterm` with the fit addon on the page, output over SSE, input and resize over POST.

## Goals / Non-Goals

**Goals:** a real shell in the worktree from the Terminal tab, with the library meks uses.

**Non-Goals:** WebSockets, several shells per change, pausing a bot.

## Decisions

- **`portable-pty` for the pseudo-terminal.** `node-pty` is Node only; `portable-pty` is the Rust equivalent, pinned like every dependency. One reader thread per shell copies output into a 256 KiB buffer and to every attached stream.
- **SSE out, POST in**, as meks does, so `tiny_http` needs no WebSocket library. Output chunks are JSON strings; a chunk that ends inside a UTF-8 sequence waits for the next one. Chunks that arrive within 10 ms share one padded event, since the chunked writer needs 8 KiB per flush.
- **The shell outlives the tab.** Switching tabs or collapsing the workspace keeps it; reopening replays what it kept. Ctrl-C on the server kills every shell.
- **`$SHELL -l`** so the person's own shell and profile apply; the UI tests pin `/bin/sh`, since a profile that prompts would hang them.
- **The theme from the tokens**, read again when the `dark` class flips, so the terminal follows Latte and Mocha.

## Risks / Trade-offs

- [8 KiB of padding per batch of output] → loopback only; the batching keeps it to a few events per line typed. The padding shortcut is already recorded in `src/ui.rs`.
- [A shell left running when the workspace closes] → by design, as in meks; it ends with the server.
