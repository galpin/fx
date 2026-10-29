## Why

`fx remove` closes an issue on GitHub as not planned. It never deletes anything, so `remove` misleads and `close` says what happens.

## What Changes

- **BREAKING** Rename the command `fx remove <issue>` to `fx close <issue>`. Behaviour is unchanged: it asks for confirmation, needs a terminal, refuses while the issue has a live change, clears the queued label and closes the issue as not planned.
- The prompt, the done message and the no-terminal error say "close" instead of "remove".
- No `remove` alias is kept: the project is young and a second name for one command is clutter.
- Rename `drive::remove` and `drive::confirm_remove` to `close` and `confirm_close`, so the code matches the command.
- The web UI's "Remove" button and copy are left alone; the issue names only the CLI.
- Update README.md, the CLI spec and tests/change.rs to match, and add a CHANGELOG line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli`: the requirement "Remove an issue" becomes "Close an issue" and names `fx close`.

## Impact

- `src/main.rs`, `src/drive.rs`, `src/api.rs`, `tests/change.rs`, `README.md`, `CHANGELOG.md`, `openspec/specs/cli/spec.md`.
- Anyone who runs `fx remove` gets clap's unknown-command error and must use `fx close`.
