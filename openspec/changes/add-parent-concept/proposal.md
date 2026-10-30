## Why

Big issues need an Explore step (#140) that turns them into parents with sub-issues. Before anything creates a parent, every part of fx must leave one alone, and later steps (#146 to #150) need the label, the sub-issue calls, the body format and the status to build on.

## What Changes

- Add `Phase::Parent` (`fx: parent`, colour `5319e7`). It is a stage label; `fx init` creates it.
- Add `Gh::sub_issues` and `Gh::add_sub_issue`, and the two endpoints in the fake `gh`.
- Add `src/parent.rs`: the parent body format (`Outline`, `parse`, `render`) and `status`.
- Triage, the queue (API), `fx go`, `fx ui` and the proposer refuse or skip a parent. The proposer also refuses any issue with open sub-issues, labelled or not.
- No change for issues without the label or sub-issues.

## Capabilities

### New Capabilities
- `parent`: the parent label, body format, status and guards.

## Impact

`src/gh.rs`, `src/parent.rs` (new), `src/triage.rs`, `src/api.rs`, `src/main.rs`, `src/drive.rs`, `src/ui.rs`, `src/init.rs`, `examples/fake_gh.rs`, `examples/eval.rs`, `tests/sandbox/mod.rs`, new tests in `tests/`, `CHANGELOG.md`.
