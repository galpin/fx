## Context

See proposal.md. `drive::live_worktree` already resolves a change to its worktree for the diff route.

## Goals / Non-Goals

**Goals:** run a command in the worktree from the page and see what it printed.

**Non-Goals:** a PTY, streaming, interactive programs, pausing a bot.

## Decisions

- **Run to completion, then reply.** One `std::process::Command` with `sh -c`, stdin from `/dev/null` so a program that waits for input gets EOF and ends. No PTY and no streaming. A request thread waits for the command, as `tiny_http` already runs one thread per request.
- **Output as two strings and a code, each cut at 1 MiB.** A command still writing past the cap is killed and the reply says so. The page prints stdout, then stderr in the deletion colour, then a non-zero exit. Order between the two streams is lost.
- **Scrollback lives in the component**, which stays mounted behind the other tabs, so it lasts while the workspace is open for that change and goes with it.

## Risks / Trade-offs

- [A command that never ends and prints nothing holds a request thread] → the page shows `running` and takes no further command until it ends; stopping the server ends it.
- [Any shell command runs as the user] → the page is loopback-only behind the session token, and the person asked for a shell.
