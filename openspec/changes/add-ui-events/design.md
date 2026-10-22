## Context

See proposal.md. `events.jsonl` is append-only, one JSON object per line, written under a file lock by every `fx` process; `log::Record` is the line's shape and carries the project. The server handles one request at a time today.

## Goals / Non-Goals

**Goals:** the log as the stream, with no new event types and no other store; a stream that survives idle hours and a closed tab.

**Non-Goals:** events for changes made on GitHub; replaying history beyond the last fifty records; WebSockets.

## Decisions

- **Tail the file by byte offset** every 300ms from a thread per stream. Only whole lines count (a line without its newline is a write in progress, as `log::read_lines` already treats it), and only records whose `project` matches are sent, as the raw line. No parsing beyond that: the page gets the same JSON the log holds.
- **A thread per request** with `std::thread::scope` around the accept loop, so a stream never blocks another request; the borrowed `Ctx` stays valid for the scope. The accept loop still checks `out::interrupted()` each tick; each stream thread does too, so Ctrl-C ends them.
- **The body is a `Read` implementation** handed to `tiny_http`, which writes it chunked. Between records it sleeps; every fifteen seconds without a record it yields `: ping`, so a closed tab turns into a write error that ends the thread.
- **Last fifty on connect**, so the pane has history and a reload shows the same list. Fifty is a guess; the page keeps at most that many.
- **The page refetches issues 500ms after the last event** rather than per event, since a bot's attempt end and a label change land close together.
- **`EventSource` with the token in the query**, since the browser API sends no headers; the server already accepts `?t=`.
- **Entry copy** is one small table from event `type` to a line, in the page. Stops that need the person are `shaped` (approval), `led` with `ask_you`, `messaged` (ready to merge) and `went_on`'s absence is not an event, so the checkpoint is shown through `checked` after the build when `checkpoints` is `after build`; that nuance is left out: the panel in `add-ui-running` shows the real stop.

## Risks / Trade-offs

- [A thread per stream and per request] → one person, a few tabs; fine.
- [The log grows; each connect reads it whole once] → the same cost `fx issues` pays on every run.
