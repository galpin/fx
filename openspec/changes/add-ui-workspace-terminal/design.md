## Context

See proposal.md. `acp::converse` appends everything a bot does to `transcripts/<issue>/<attempt>-<stage>.log`; checks write `checks.log`. Nothing watches those files today.

## Goals / Non-Goals

**Goals:** show the transcripts and follow them as they grow.

**Non-Goals:** a shell, a PTY, pausing a bot.

## Decisions

- **One route returns every transcript**, tail-cut, rather than a list and a file route: a change has a handful, and a 64 KiB tail each is what a person reads.
- **A `<pre>` per transcript** on the code tokens; no terminal emulator, since the transcripts are plain text. If an interactive terminal is added later, use `xterm.js` then.
- **Polling while driven**, every three seconds, as the Changes tab does; otherwise only on events.

## Risks / Trade-offs

- [Re-sending 64 KiB every three seconds] → it is one loopback request; sending only the bytes after an offset would be the next step.
