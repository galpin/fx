## Why

`fx remove` closes the issue on GitHub as not planned. The name `close` says what it does. The command has not been released, so no alias is kept.

## What Changes

- **BREAKING** Rename `fx remove <issue>` to `fx close <issue>`. Behaviour is unchanged. `fx remove` is no longer a command and `fx --help` lists `close`.
- The confirmation prompt and messages name the new command, for example `Close #12?`.
- The README, the CLI spec, the changelog line (#119) and the tests say `fx close`.
- The Rust functions `confirm_remove` and `remove` are renamed to `confirm_close` and `close`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli`: the requirement "Remove an issue" becomes "Close an issue", with `fx close`.

## Impact

`src/main.rs`, `src/drive.rs`, `tests/change.rs`, `README.md`, `CHANGELOG.md`. The web UI is unchanged.
