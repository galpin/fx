## 1. Label and sub-issue calls

- [ ] 1.1 Add `Phase::Parent` first in `Phase::ALL` (label, colour, name); update the count test in `src/init.rs`, the label lists in `tests/sandbox/mod.rs` and `examples/eval.rs`, and test that parent beats queued in `Issue::phase()`
- [ ] 1.2 Add `Gh::sub_issues` and `Gh::add_sub_issue` (numeric id via `GET issues/{child}`) and both endpoints in `examples/fake_gh.rs`

## 2. Body and status

- [ ] 2.1 Make `triage::canonical`, `ORIGINAL`, `TITLE` `pub(crate)`; add `src/parent.rs` with `Outline`, `Later`, `parse`, `render` and round-trip tests including the Original issue section
- [ ] 2.2 Add `parent::status` and unit tests for Exploring, the counts line (zero counts left out) and All merged

## 3. Guards

- [ ] 3.1 Triage: return early after `gh.view` for a parent; test in `tests/triage.rs`
- [ ] 3.2 Queue API: refuse a parent; test in `tests/` with the sandbox
- [ ] 3.3 `fx go`: refuse parents in `go_all` before the single-issue return, naming open sub-issues; sandbox test
- [ ] 3.4 `fx ui`: test that `Driver::fill` skips a parent also labelled queued
- [ ] 3.5 Proposer: check `Gh::sub_issues` before the propose stage in `src/drive.rs`; test with and without the label

## 4. Finish

- [ ] 4.1 Add a CHANGELOG line under Unreleased (#145); run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`
