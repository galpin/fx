## 1. Command

- [ ] 1.1 In `src/drive.rs`, add `go(ctx, number, skip_approval, yolo)` per the design, replacing `shape` and `build`; in the `Next::Approve` arm, when `skip_approval` is set, append `Approved { automatic: true }` and print the summary and estimate instead of prompting
- [ ] 1.2 In `src/main.rs`, replace `Shape` and `Build` with `Go { issue, skip_approval, yolo }` (help "Start or continue the issue's change until it needs you", `skip_approval` conflicts with `yolo`); triage's offer asks `Start it now?` and calls `drive::go`
- [ ] 1.3 Rename `fx shape`/`fx build` in hints and errors in `src/drive.rs`, `src/issues.rs` and `src/triage.rs` to `fx go`

## 2. Tests and evals

- [ ] 2.1 Update `tests/*.rs` and `examples/eval.rs` to `fx go`, including the `fx build 18` and `fx shape 12` assertions
- [ ] 2.2 Add tests: `--skip-approval` on a change waiting for approval records an automatic approval and stops at `Merge?`; `--yolo` with a live change refuses; `fx shape` and `fx build` are rejected

## 3. Docs

- [ ] 3.1 Update the `README.md` and `docs/concepts.md` command tables, examples and the `fx shape`/`fx build` sections to a single `fx go` section
- [ ] 3.2 Run `just check` and `openspec validate replace-shape-build-with-go --strict`
