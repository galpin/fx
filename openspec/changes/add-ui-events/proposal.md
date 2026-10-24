## Why

Everything factory does is a line in `events.jsonl`, written by whichever `fx` process did it. The page needs to see those lines as they land, so the activity pane, the running list and the floor can move without polling GitHub.

## What Changes

- `GET /api/events`: Server-Sent Events. On connect it sends the project's last fifty records, then every record appended after, each as one JSON line. A comment line every fifteen seconds keeps the connection alive and lets the server notice a closed tab.
- The server handles each request on its own thread, so a long-lived stream never blocks another request.
- The page keeps the stream open, refetches issues shortly after any event arrives, and shows the Activity pane: the events newest first, each with its time, a dot (signal for a stop that needs you, green for a merge), the issue number and title, and a short line for what happened. The header's activity toggle carries the count of events not yet seen; key `A` opens and closes the pane; it docks at the right, 340px, and slides over the content below 1100px.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the events route and the Activity pane.

## Impact

- `src/ui.rs`: a thread per request; the SSE route and the log tail.
- `ui/src`: the events store, the Activity pane, the header toggle.
- `tests/ui.rs`: the stream.

## Design references

`docs/design/README.md`: Layout reference (Header: activity toggle; Activity), Motion (Spatial for the pane's width), Colour rules (signal only for needs you), Keymap (`A`). Inventory: S1 (activity toggle), S6.

## Fidelity

Matches the prototype: the 36px toggle with its unseen count, the pane's width and its slide, the entry layout (mono time, 8px dot, number and text, title). Adapted: entries come from factory's events, so the wording follows the event log (proposal ready, checks passed, review found findings, merged) rather than the prototype's four stages; the last fifty events show on open so the pane is never empty. Compare against: the pane open in Issues and in Agents, the header badge with unseen events, below 1100px, Latte and Mocha.

## Simplicity

Left out: GitHub-side changes as events (the page refetches on focus and on a timer), filtering, clicking an entry to open the run (that lands with `add-ui-agent-panel`), persistence of the seen count.
