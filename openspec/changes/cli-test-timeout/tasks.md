## 1. Runner

- [x] 1.1 In `tests/sandbox/mod.rs`, set `.process_group(0)` in `command()` and add `pub fn run(command: Command, limit: Duration) -> Output` that spawns with piped output, drains both pipes on threads, polls `try_wait`, and on expiry `killpg`s the group, joins the readers and panics with args, limit, stdout and stderr
- [x] 1.2 Route `fx_with` and `fx_typing` through `run` with a 60s constant; keep the pty master alive until `run` returns

## 2. Verify

- [x] 2.1 Add a test in `tests/foundation.rs` running a sleeping shell under a 1s limit: it panics with the partial stdout and leaves no sleeping child
- [x] 2.2 `cargo test`, `cargo clippy -- -D warnings` and `cargo fmt` pass; note the slowest test's time is well under 60s
