## Why

Reading an issue often ends in fixing its title, adding a detail, or asking the reporter something. The reader can do that in place, writing back to GitHub through `gh` as the CLI does.

## What Changes

- `POST /api/issues/:n` with `{ title?, body? }` edits the issue's title and body through `gh issue edit`; `POST /api/issues/:n/comments` with `{ body }` adds a comment through `gh issue comment`.
- The reader edits the title in place: click it or the pencil, Enter saves, Esc cancels. It edits the description as Markdown in a field, with factory's issue format and the collapsed original left as they are; Cmd or Ctrl Enter saves, Esc cancels. A composer under the comments posts a comment. The page refetches after each write, and a write that fails keeps the text in the field.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the edit and comment routes and the reader's editing.

## Impact

- `src/gh.rs`: `edit_title`.
- `src/api.rs`: the two routes.
- `examples/fake_gh.rs`: `--title` on `issue edit`.
- `ui/src/components/Issues.tsx`: editing and the composer.
- `tests/ui.rs`: both routes.

## Design references

`docs/design/README.md`: Layout reference (Issues view: reader, composer), Type, Colour rules (primary fill for Save and Comment). Inventory: I4, I5.

## Fidelity

Matches the prototype: the pencil that shows on hover, the title field at 24px with the ring border, the body as a mono textarea, the Save and Cancel pair, the composer with its avatar and Comment button. Adapted: the body is edited as the Markdown GitHub holds, including factory's issue format; an edit makes the triage verdict stale, as the CLI documents. Compare against: the reader with the title in edit, with the body in edit, and the composer, Latte and Mocha.

## Simplicity

Left out: editing comments, labels or assignees, previewing Markdown while editing, and drafts that survive a reload.
