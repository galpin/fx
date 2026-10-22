## Context

See proposal.md. `Gh::edit_body` and `Gh::comment` already exist for triage; a title edit is one more `gh issue edit` flag. The page's `act` helper posts JSON and refetches.

## Goals / Non-Goals

**Goals:** the three writes the CLI already makes to an issue, from the reader.

**Non-Goals:** rich editing, previews, anything the CLI does not write to an issue.

## Decisions

- **One route for title and body**, since both are `gh issue edit`; the composer has its own, since a comment is a different write.
- **The body is edited raw.** Factory's issue format and the collapsed original are part of the body on GitHub; the page shows them as they are rather than hiding them, and a blank save is a cancel, so a save does not lose them by accident.
- **Keys match the prototype**: Enter saves a title, Cmd or Ctrl Enter saves a body or sends a comment, Esc cancels. The page's own shortcuts already stay quiet inside fields.
- **No optimistic update**: the refetch after the write shows what GitHub holds, as every other write on the page does.

## Risks / Trade-offs

- [A body edit makes the triage verdict stale] → by design, as docs/concepts.md says: the next triage rewrites from the edited body.
