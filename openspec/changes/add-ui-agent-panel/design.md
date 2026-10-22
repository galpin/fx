## Context

See proposal.md. Each CLI stop is one `Steps` method that labels, prints, prompts and, on an answer, appends one event (`Approved`, `Revised`, `WentOn`, `Answered`, `Messaged`) and relabels. `Steps::merge` loops on `Merge?` and calls `land`, which rebases, rechecks, pushes and squash-merges. `fx ui` never prompts, so every stop returns `later`.

## Goals / Non-Goals

**Goals:** every decision goes through the same event the CLI records, then the same driver, so the log reads the same whoever decided.

**Non-Goals:** new stops, new events, acting on a change another process drives.

## Decisions

- **`drive::decide(ctx, n, Decision)`** holds the change's lock, folds it, matches the decision against the change's next step, and records it through the same `Steps` method the prompt branch calls (`approve_now`, `record_revision`, `go_on`, `record_answer`, `set_message`, `drop_now`), so the CLI and the page cannot drift. For every decision but `drop` and `message`, the route then calls `Driver::start(n)` so the usual `go` carries on.
- **Merge runs on a drive thread** through `Driver::run(n, closure)`, a generalisation of `start` that takes the job to run. The job is `decide` with `Decision::Merge`: it calls `Steps::land` with the recorded message and keeps driving when `land` sends the change back for a fix. `Steps::land` becomes `pub(crate)`.
- **Drop** reuses `discard` and the label clearing from `fx drop` without its terminal confirmation; the page asks instead.
- **Request bodies.** `respond` reads the body of every `POST` and the route parses it as JSON; `decide` is the first route to need one.
- **The panel is one component fed by the selected run.** The workspace is another, mounted only while open. The morph is a `clip-path` transition on a wrapper both share, the prototype's `panelClip` and `toggleExpand` in CSS terms: the wrapper's `inset` goes from the panel's rectangle to zero over the spatial step, and back.
- **Keys** extend the page's table: `e` toggles the workspace when a run is selected on Agents, `Escape` closes the workspace, else the panel, else nothing.

## Risks / Trade-offs

- [A decide on a change `fx go` drives in a terminal] → `decide` takes the lock and refuses with the holder's process id, as `fx go` would.
- [`land` takes minutes] → it runs on the drive thread; the page shows the run as driven and refetches on the events it appends.
