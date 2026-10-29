## Why

Reading an issue means leaving the terminal for GitHub. No command prints an issue's body or its comments.

## What Changes

- Add `fx show <issue>`: prints the issue's header (number, title, state, author, created date, labels, URL), its body, and every comment in order with author and date.
- `Gh::view` also asks for `closedAt`, so the header can say open or closed.
- README: a row in the command table and an `fx show` section.

Out of scope: editing, commenting, the change's diff or costs, the web UI.

## Impact

- `src/main.rs`, `src/gh.rs`, a new `src/show.rs`, `README.md`, `tests/show.rs`.
- Spec: `cli`.
