## Context

See proposal.md. `act` in `ui/src/lib/issues.ts` posts, refetches, sets the error after the reload and resolves with whether the write worked. The reader already keeps its text when that is false. `gh issue create` prints the new issue's URL.

## Goals / Non-Goals

**Goals:** create an issue with a title and description from the Issues view, and lose nothing the person typed when it fails.

**Non-Goals:** anything the issue does not ask for: labels, assignees, templates, selecting the new issue.

## Decisions

- **One route, `POST /api/issues`**, beside the existing edit route on `/api/issues/:n`. It answers `{ number }`, read from the last path segment of the URL `gh` prints.
- **The body goes on stdin** with `--body-file -`, as `edit_body` does, so Markdown needs no shell escaping. Title is required and trimmed; an empty description is allowed, as on GitHub.
- **The composer takes the reader's place** in the article pane, and the form's state lives in `Issues`, so opening another backlog row closes it. Opening a row while it holds text discards the text, as leaving an edit does.
- **Close only on success.** `onCreate` resolves with the boolean `act` gives; on false the composer stays open with its fields and the page's error line shows the message.
- **No selection after create.** The new issue appears in the backlog on the refetch; opening it is the person's next click.
- **Keys match the existing composers:** Cmd or Ctrl Enter creates, Esc cancels, and Enter alone in the title field moves nothing.

## Risks / Trade-offs

- [`gh` output format changes] → the number is parsed from the URL's last segment, and a parse failure reports the output rather than guessing.
- [A new issue lands unlabelled] → `inBacklog` is any issue not queued and not live, so it shows in the backlog without factory labels.
