## 1. Share the loop

- [ ] 1.1 Move `answer_questions` to `src/triage.rs` and add `triage::settle`; make `triage_one` use it. Existing `fx triage` tests still pass.

## 2. Ask from fx go

- [ ] 2.1 Add `ask: bool` to `drive::go`; use `triage::settle` when set and no fresh ready verdict exists. Pass true only from the single-issue branch of `go_all`; false from the threads, `triage_one` and `src/ui.rs`.
- [ ] 2.2 Tests in `tests/triage.rs` for `fx go`: answering (one unsigned comment, triaged again, ready starts the change), later (nothing posted, command ends), unattended and several issues (nothing asked).

## 3. Docs

- [x] 3.1 README `fx go` step 1 updated with the proposal; the specs come from the deltas.
