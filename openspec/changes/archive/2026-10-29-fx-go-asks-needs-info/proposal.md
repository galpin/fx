## Why

When `fx go <n>` triages an issue as needs info, it prints the verdict and stops, although `fx triage <n>` would ask the questions in the terminal. The person has to run `fx triage`, answer, then run `fx go` again.

## What Changes

- `fx go <n>` with one issue number, in a terminal, asks the needs-info questions the way `fx triage` does, posts the answers as one unsigned comment, and triages again. A ready verdict carries on with the change in the same command; needs info asks again; **later** ends the command.
- With no terminal, under `FACTORY_YES`, or with several issue numbers, `fx go` asks nothing, as now.
- The ask-and-retriage loop moves out of `triage_one` into one function that `fx triage` and `fx go` both call. `fx triage` behaves as before.
- The README's `fx go` section and the cli and triage specs describe it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `triage`: `fx go` answers needs-info questions like `fx triage`.
- `cli`: `fx go` with one issue asks needs-info questions in a terminal.

## Impact

`src/main.rs`, `src/drive.rs`, `src/triage.rs`, `README.md`, `tests/triage.rs`. `fx ui` calls `drive::go` too and must keep asking nothing.
