## Why

`fx go` drives one issue per run. To work on several issues a person opens a terminal for each, and the output of one run says nothing about which issue it concerns once they are side by side. Issue #38 asks for `fx go 1 2 3` to drive them all from one invocation, with every line and prompt labelled by its issue.

## What Changes

- `fx go` takes one or more issue numbers. Duplicates are dropped.
- With several issues, each is driven at the same time on its own thread. A failure in one does not stop the others.
- With several issues, every line of output starts with `#N`, the issue it is about. A single `fx go N` prints exactly what it does today.
- With several issues, a prompt names its issue (`#2 Go on?`). Prompts take one process-wide lock, so only one is on screen and reads stdin at a time. The other changes keep working while one waits.
- The first Ctrl-C stops every change, as it stops one today; the second exits at once. Nothing is removed.
- Exit code across issues: `130` if interrupted, else `1` if any change failed, else `0`. Each failure is reported with its issue number.
- Out of scope: `--all`, a live table, and any change to how one change is shaped, built or merged.

## Impact

- `src/main.rs`: `Go` takes `Vec<u64>`; a new `go_all` runs the threads and folds the results.
- `src/out.rs`: a per-thread issue label that prefixes output and prompts, and a prompt lock.
- `src/drive.rs`: no change to `go`.
- Spec: `cli` (Output, Prompts at every stop, Interrupting stops, Exit codes).
