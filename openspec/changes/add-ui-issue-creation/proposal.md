## Why

The page can edit an issue and comment on it, but not create one, so reporting a new problem still means the GitHub site or `gh`. The Issues view can create the issue in place, as `gh issue create` does.

## What Changes

- `POST /api/issues` with `{ title, body? }` creates an issue through `gh issue create` and answers with its number. A blank title is refused; a blank description is allowed.
- The Backlog header has a New issue control. It opens a composer in the reader's place with a title field and a Markdown description field. Create submits, Cmd or Ctrl Enter submits, and Esc or Cancel closes it. The page refetches after the write, so the new issue shows in the backlog. A write that fails shows its error and keeps the title and description.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the create route and the New issue composer.

## Impact

- `src/gh.rs`: `create_issue`.
- `src/api.rs`: the route.
- `examples/fake_gh.rs`: `issue create`.
- `ui/src/components/Issues.tsx`: the control and the composer.
- `ui/src/App.tsx`: wires the write through `act`.
- `tests/ui.rs`: the route.

## Design references

`docs/design/README.md`: Layout reference (Issues view: Backlog header, reader, composer), Type, Colour rules (primary fill for Create).

## Fidelity

Reuses the look of the reader's title field and description textarea, and the Save and Cancel pair. Compare against: the composer empty, filled and showing an error, Latte and Mocha.

## Simplicity

Left out: labels, assignees, issue templates, previewing Markdown, drafts that survive a reload, and opening the new issue after it is created.
