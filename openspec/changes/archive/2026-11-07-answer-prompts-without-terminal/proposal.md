## Why

An agent that drives fx has no terminal. To answer `Approve?` and `Merge?` it needs a pseudo-terminal and delayed input, which holds the change's lock so the UI hides its buttons, and `fx drop` refuses outright without a terminal. Agents also have no stable way to read state. (#234)

## What Changes

- `fx go N --approve` answers `Approve?` with yes on a proposal that waits for approval and carries on to the next stop. Unlike `--skip-approval`, it still prints the proposal and logs a person's approval, not an automatic one.
- `fx merge N --yes` answers `Merge?` with yes, never `edit message`.
- `fx drop N --yes` drops without asking.
- Without a terminal and without the flag, each command stops at the prompt, prints how to answer (names the flag) and exits `0`, holding no lock. `fx drop` no longer errors in that case.
- `fx issues --json` and `fx show N --json` print machine-readable state.

## Impact

- Code: `src/main.rs` (flags), `src/drive.rs` (approve, drop, stop line), `src/merge.rs` (merge prompt, stop line), `src/issues.rs` and `src/show.rs` (JSON).
- Specs: `cli`, `change`, `merge`.
- Docs: README, `docs/concepts.md`, CHANGELOG.
