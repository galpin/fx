## Context

`POST .../explore/file` returns `{}` at once; the work runs on a thread that later clears `busy`, extends `filed`, and pushes a `factory` message (lines, or "Filing stopped: …"). So the outcome is read from polled state, not from the POST.

## Decisions

- **Outcome from state, kept in `Explore.tsx`.** On click, remember the numbers in `state.filed` and the count of messages. When `busy` is false again, the issues filed are the `filed` entries whose number was not remembered; a new `factory` message starting "Filing stopped" is the failure. No new endpoint or field.
- **Request errors.** A rejected POST sets the same status line to the error message instead of `.catch(() => {})`.
- **Placement and styling.** A `role="status"` block under the chat log (`role="alert"` for failures, `text-destructive`), following the design-language skill. A new file, new click or closing clears it.
- **Links.** Each issue links to the parent's `url` with its number swapped for the issue's; without a `url`, it shows `#N` as text.
- **Zero new issues** (only edits or removals filed) reads "Filed changes" with no links, and still shows the continue-or-close note.
