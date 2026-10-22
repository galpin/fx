## Why

A change lives in its own worktree, but nothing tells you where. To work in it by hand you must work out the path yourself. A command that prints the path lets you run `cd (fx path 12)` or `pushd (fx path 12)`.

## What Changes

- New command `fx path <issue>` prints the path of the issue's change worktree, alone on one line of stdout, with no colour or other text.
- An issue with no live change (merged, dropped or never started) fails with `#12 has no change` on stderr and exits `1`, as `fx diff` does.
- A live change whose worktree directory is missing fails with a message saying so and exits `1`.
- A failed change keeps its worktree, so its path still prints.
- `fx diff` and `fx path` share one check for the live change and its worktree.
- The command is listed in `fx --help` and documented in README.md next to the other commands.

## Capabilities

### New Capabilities

### Modified Capabilities

- `cli`: adds the `fx path` command.

## Impact

- `src/main.rs`: a `Path` subcommand.
- `src/drive.rs`: `path`, and a helper shared with `diff`.
- `tests/`: a test for `fx path`.
- README.md: the command table and a `### fx path` section.
