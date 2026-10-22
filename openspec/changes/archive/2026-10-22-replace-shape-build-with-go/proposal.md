## Why

`fx shape` and `fx build` do the same job, carrying an issue's change forward until it needs the person, and differ only in whether a change exists yet. Each refuses with an error pointing at the other, so the person must know the stage when the log already does. One command removes that.

## What Changes

- **BREAKING**: remove `fx shape` and `fx build`; add `fx go <issue>` ("Start or continue the issue's change until it needs you"). No aliases.
- No live change: triage if the verdict is missing or stale, propose, stop for approval. A live change: carry it on from where it stands.
- `--skip-approval` works in both cases. On a change already waiting for approval it records an automatic approval in the log and carries on. Today it is ignored there.
- `--yolo` is unchanged: skips triage, proposal and approval, and refuses when a change is live. It conflicts with `--skip-approval`.
- Every hint and error naming the old commands names `fx go`, including triage's offer, which becomes `Start it now?`.
- README, `docs/concepts.md`, specs, the eval runner and the CLI tests use `fx go`. Commit and PR title use `feat!`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `change`: `fx go` replaces `fx shape` and `fx build`; skipping approval and yolo now describe `fx go`.
- `cli`: examples name `fx go`.
- `triage`: the offer to continue is `Start it now?` and carries on as `fx go`.
- `evals`: the runner runs `fx go 1`.

## Impact

`src/main.rs`, `src/drive.rs`, `src/issues.rs`, `src/triage.rs`, `examples/eval.rs`, `tests/*.rs`, `README.md`, `docs/concepts.md`, and the four specs above. `openspec/changes/archive/` is history and stays as is. `fx triage`, `fx merge`, `fx diff` and `fx drop` keep their behaviour; only the hints in their messages change.
