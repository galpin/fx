## Why

The Issues view is where the person decides what to work on. It needs the backlog, a reader for the issue, and the Queue action that `fx` already understands as the `fx: queued` label.

## What Changes

- `GET /api/issues`: the open issues as `fx issues` sees them, with author, creation time, comments, labels, kind, stage, standing (needs you, in flight, queued, rest), whether a change is live and whether a process drives it. Ordered as `fx issues` orders them.
- `POST /api/issues/:n/queue` adds `fx: queued`; `DELETE` removes the stage label, and refuses on an issue with a live change (that is a drop).
- The Issues view: the backlog list (number, title, labels, author, age, comment count), the reader (title, labels, sanitised GitHub-flavoured Markdown, comments), the action beside the title (Queue, Remove from queue, Running with Open in Agents, or Merged), and the Queue section of the side panel.
- Keys `J` and `K` move through the backlog, `Q` queues the selected issue.
- The page refetches issues after each of its writes, when the window regains focus, and once a minute. Errors from the server show in one line under the header.
- `gh` reads gain `author` and `createdAt`; `Gh::edit_title` exists for `add-ui-issue-editing`.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the issues routes and the Issues view.

## Impact

- `src/api.rs`: the JSON routes, moved out of `src/ui.rs` which now only serves.
- `src/gh.rs`: `author`, `createdAt`, `Serialize` on the issue types, `kind()`, `edit_title`.
- `src/issues.rs`: `Standing` and `standing` shared with the API.
- `examples/fake_gh.rs`: `author` and `createdAt` as `gh` returns them.
- `ui/src`: the Issues view, labels, Markdown, the issues store.
- `tests/ui.rs`: the routes.

## Design references

`docs/design/README.md`: Colour rules (label tones, primary fill for Queue), Type, Layout reference (Issues view), Keymap. Inventory: I1, I2, I3, I6, Q4 (the list, without reorder), S3 (`J`, `K`, `Q`).

## Fidelity

Matches the prototype: the three-column layout and widths, backlog rows (mono number, two-line title, label chips, meta line), the selected row's left bar and popover fill, the reader's meta line, 24px title with its action beside it, comment cards with initials, the Queue section with its chevron. Adapted: labels use GitHub's names (`enhancement` takes the feature tone, `fx: needs info` the needs-info tone). The body is real Markdown, including factory's issue format and its collapsed original. The queue has no reorder and is ordered by issue number. The reader's "running" copy comes from the change's stage label. The side panel's Running section lands with `add-ui-running`. Compare against: the Issues view with an issue selected, a queued issue selected, the queue with two entries, in Latte and Mocha.

## Simplicity

Left out: backlog filters, reorder, editing and the composer (`add-ui-issue-editing`), the running issue's reader until `add-ui-running` gives it data, label colours from GitHub.
