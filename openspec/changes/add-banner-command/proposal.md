## Why

`fx` has no lightweight command that just greets you. `fx banner` prints a small ASCII cat, a friendly way to check that fx runs.

## What Changes

- New command `fx banner` prints an ASCII art cat on stdout and exits `0`. It takes no arguments or flags.
- The art is plain ASCII, fits in 80 columns, and is a constant in the code. No new dependency.
- The command is listed in `fx --help` with a one-line description and documented in README.md.

## Capabilities

### New Capabilities

### Modified Capabilities

- `cli`: adds the `fx banner` command.

## Impact

- `src/main.rs`: a `Banner` subcommand, dispatched like `Costs`.
- `src/out.rs`: the cat constant and a function that prints it.
- `tests/`: a test for `fx banner`.
- README.md: the command table and a `### fx banner` section.
