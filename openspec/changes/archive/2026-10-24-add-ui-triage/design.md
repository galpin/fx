## Context

`triage::triage` is the whole of `fx triage <n>`: it refuses a live change, runs the triager, then writes the body, kind label, stage label and verdict comment together, and logs the verdict. The terminal's `Start it now?` prompt lives in `triage_one`, not in `triage`. The server handles each request on its own thread, so a route may block on the agent.

## Goals / Non-Goals

**Goals:** the CLI's triage from the reader, without queuing.

**Non-Goals:** anything in the proposal's Left out list, and any change to Queue or the driver.

## Decisions

- **The route is synchronous.** It calls `triage::triage` on its request thread and answers when it ends. The page does not freeze, because the browser's fetch is async, and the error comes back as the response the page already shows. Running it through the driver would take a slot from the run limit and lose the error, since the driver only prints failures.
- **The refusal is triage's own.** The route adds no check, so the message is the CLI's and the two cannot drift.
- **The running state is the page's.** `App` holds the set of issue numbers being triaged, kept above the reader so it survives picking another issue. The reader shows `Triaging…` in place of Queue and Triage. Navigating away and back keeps it. A reload loses it while the server finishes the work; the next refetch shows the result.
- **Triage is hidden on a queued issue.** Triage replaces the stage label, so it would silently unqueue the issue. The person removes it from the queue first.
- **No `Start it now?`.** Triage never queues, so the driver cannot start the change.

## Risks / Trade-offs

- [Two Triage requests for one issue, from two tabs or the CLI, race] → the page disables the action while its own request runs; the CLI has the same exposure today.
- [A queue write during triage starts the driver's own triage] → the reader hides Queue while triaging.
