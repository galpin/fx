## Why

Queueing an issue in the page does nothing until someone runs `fx go`. For the UI to be worth opening, the server must drive changes itself: start queued issues when there is room, keep going until a change needs the person, and show what runs.

## What Changes

- `fx ui` never prompts. Every stop in a change (approval, checkpoint, a question, the merge) records its labels and returns, as a command without a terminal does, so the page can show the stop and a later OpenSpec change (`add-ui-agent-panel`) can act on it.
- A new `limit` setting, default 2: how many changes the server drives at once. It belongs to the person, like `agents` and `tiers`.
- The server drives changes: at start, after each queue write, when a drive ends, and once a minute, it starts the next queued issues by number while fewer than `limit` run, each on its own thread holding the change's lock as `fx go` does. `POST /api/runs/:n/resume` drives a live change nobody is driving. `POST /api/limit/:n` sets the running limit for this server.
- `GET /api/runs`: the limit and every live change folded from the log: its next step, lane, the stop it waits at with its detail (the proposal's summary, the lead's question, the commit message), whether a process drives it, its attempts and cost, and its latest summary.
- The page: the Running section of the side panel in both views (dot, number, title, stage bar, state; needs you first), the agent limit stepper, the needs-you badge on the Agents tab, the Queue collapsed on Agents and open on Issues, and a Resume action on a stopped run. Runs refetch on events.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the runs and limit routes, the driver, the Running panel and badge.
- `settings`: the `limit` key.
- `cli`: `fx ui` stops without prompting.

## Impact

- `src/out.rs`: a process-wide switch that turns every prompt into "later".
- `src/settings.rs`: `limit`.
- `src/ui.rs`: the driver and its threads; `Ctx` shared by `Arc`.
- `src/api.rs`: `/api/runs`, `/api/limit/:n`, `/api/runs/:n/resume`; the queue write asks the driver to fill.
- `src/change.rs`: a name for each `Next`, for the page.
- `ui/src`: the Running panel, the stepper, the badge, the runs store.
- `tests/ui.rs`: the driver takes a queued issue through triage and shaping to the approval stop, and the runs route shows it.
- README.md and docs/concepts.md: the server drives; `limit`.

## Design references

`docs/design/README.md`: Layout reference (Running/Queue panel), Glossary (Running, Queue, Agent limit, Has a question, Ready for review), Colour rules (signal dots). Inventory: Q1, Q2, Q3, Q4 (collapsed on Agents), S5, A7.

## Fidelity

Matches the prototype: the panel's geometry in both views, the row layout (8px dot, mono number, title, the segmented stage bar, state text at the right), the stepper's 30px buttons, "Nothing running." and "Nothing queued.", the Queue chevron. Adapted: five lanes from the change's next step (Shape, Build, Check, Review, Merge) instead of four. The stage bar fills the lanes passed and half of the current one. State copy follows factory's stops: "Has a question" for a question, an approval or a checkpoint, "Ready for review" at the merge, "Stopped" for a live change nobody drives, and otherwise the step in progress. A stopped run gets a Resume action. Compare against: the panel with two running and one needing you, the limit at 2 with four queued, in Latte and Mocha, in both views.

## Simplicity

Left out: reorder, pause, per-change limits, the stop's actions (approve, answer, merge), which `add-ui-agent-panel` adds, restarting a failed change, and persisting a limit changed in the page (edit the settings file for that).
