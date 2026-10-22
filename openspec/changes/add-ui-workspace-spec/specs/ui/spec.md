## ADDED Requirements

### Requirement: The spec route

`GET /api/runs/:n/spec` SHALL return the live change's proposal name and every file under its `openspec/changes/<proposal>/` folder in the change's worktree, each with its path relative to that folder and its text. For a change with no proposal yet, the route SHALL return an empty list.

#### Scenario: A shaped change
- **WHEN** #12's change is shaped as `send-once`
- **THEN** the route lists `proposal.md`, `tasks.md` and `specs/delivery/spec.md` with their text

### Requirement: The Spec tab

The workspace's Spec tab SHALL list the change's documents and show the chosen one rendered as Markdown. For `tasks.md` the list SHALL show the tasks done of the total, and the rendering SHALL show each task as done or to do.

#### Scenario: Tasks in progress
- **WHEN** `tasks.md` holds three tasks and one is ticked
- **THEN** the list reads `1/3` beside it and the document shows one task done
