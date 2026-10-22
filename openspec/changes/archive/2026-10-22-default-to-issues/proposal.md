## Why

`fx issues` is the command used most, yet bare `fx` only prints help. Running `fx` on its own should show the issues.

## What Changes

- `fx` with no subcommand runs `fx issues`.
- `fx --help` and `fx -h` still list every subcommand; the help text says that bare `fx` lists issues.
- Bare `fx` needs a repository like any other command, so outside one it prints the same error as `fx issues` and exits `1` instead of printing help.
- README.md and docs/concepts.md say that bare `fx` lists issues.

## Capabilities

### New Capabilities

### Modified Capabilities

- `cli`: a command line with no subcommand runs `fx issues`.

## Impact

- `src/main.rs`: the subcommand becomes optional; `None` runs `Command::Issues`.
- `tests/foundation.rs`: a test for bare `fx`.
- README.md, docs/concepts.md.
