## ADDED Requirements

### Requirement: The exec route

`POST /api/runs/:n/exec` with `{command}` SHALL run the command with `sh -c` in the live change's worktree with no stdin and SHALL reply with its stdout, stderr and exit code when it ends, each cut at 1 MiB, killing a command that writes past the cap. It SHALL refuse an issue with no live worktree.

#### Scenario: A command with output on both streams
- **WHEN** the body is `{"command":"git status --short; echo oops >&2; exit 3"}` for a change whose README is edited
- **THEN** the reply has `out` ` M README.md`, `err` `oops` and `code` 3

### Requirement: The Terminal tab

The workspace's Terminal tab SHALL show the worktree path, a prompt line and the commands run with their output on the code surface, scrolled to the end. Enter SHALL run the draft, up and down SHALL walk the history, and `clear` or Ctrl-L SHALL clear the scrollback. While a command runs the tab SHALL say so and take no other command.

#### Scenario: Run the tests
- **WHEN** the person types `cargo test` and presses Enter
- **THEN** the command and its output appear, with a non-zero exit shown in the deletion colour
