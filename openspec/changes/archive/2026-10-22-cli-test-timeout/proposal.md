## Why

The CLI tests run `fx` with `Command::output()` and wait without limit. When `fx` and the scripted agent wait on each other, the test hangs, and so do `cargo test` and any `fx go` check running it. On #11 both processes sat idle for over six minutes holding the lock, with nothing in the log.

## What Changes

- The test sandbox gives every `fx` run a 60s limit. On expiry it kills `fx` and its children, then fails the test with the args and the stdout and stderr received so far.
- No change to `src/`, no new dependency, no change to any test file.

## Capabilities

### New Capabilities

### Modified Capabilities
- `cli`: CLI tests fail instead of hanging when `fx` stalls.

## Impact

- `tests/sandbox/mod.rs` only. Both `fx_with` and `fx_typing` share the new runner.
