## Decisions

- **One `run(command, timeout)`** in `tests/sandbox/mod.rs`, used by `fx_with` and `fx_typing`, so the limit lives in one place. It is `pub` so a test can call it with a short limit; the public `fx*` methods gain no parameter. It spawns with piped stdout and stderr, then polls `try_wait`.
- **Drain pipes on two reader threads** (std only). Polling alone would deadlock if the child fills a pipe, and the threads also hold the partial output for the failure message. They are joined after the child exits or is killed.
- **Kill the process group.** `command()` sets `.process_group(0)` (std `CommandExt`). On timeout, `libc::killpg(pid, SIGKILL)` takes down `fx` and `fake_agent` together; `Child::kill` would leave `fake_agent` holding the lock. `libc` is already a dev-dependency. `src/` never calls `setsid`, `setpgid` or `process_group`, so `fx`'s children stay in the group. A grandchild that escapes would keep a pipe open and block the join, so the builder confirms this with the check below.
- **`fx_typing`** keeps the pty slave as stdin and drops the master only after `run` returns, as now. A new process group leaves the pty's session untouched, and fx only reads from it.
- **Timeout** is a constant of 60s, well above the slowest test. The builder times the suite once to confirm.
- **Failure message** is a panic naming the args, the limit, and the captured stdout and stderr.

## Test

A sandbox test runs `run` on a command that sleeps (`sh -c 'echo started; sleep 300 & wait'`) with a 1s limit, and asserts it panics with the partial stdout in the message and that the sleeping child is gone. It goes in `tests/foundation.rs`.
