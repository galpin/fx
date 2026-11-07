## Why

Part of #238. factory stops for the person at every proposal and merge. To stop only where a person is needed, it must first decide, per change, whether it needs an OpenSpec proposal (`spec`) and how much human review it needs (`human`). This change decides and records both in shadow mode, so the decisions can be checked against real runs before anything acts on them.

## What Changes

- A new bundled skill, `review-required`, holds the criteria and examples for `spec` (`yes` or `no`) and `human` (`none`, `merge` or `full`).
- The triager's verdict gains `spec`, `spec_reason`, `human` and `human_reason`. The reviewer's report gains the same four.
- fx computes floors from the diff: a change is at least `merge` when it touches `openspec/specs/`, a `Cargo.toml` or `package.json`, `.github/`, or any path containing `auth`, or when it changes more than `limits.files` files or `limits.lines` lines. A bot cannot lower a floor.
- A new `judged` event records the reviewer's decision after the review: the reviewer's `spec`, the highest of the triager's, the reviewer's and the floor for `human`, the reasons, and the floors that applied. The reviewer never lowers `human`.
- The current decision is the latest `judged` event, else the latest verdict's. It shows in the triage comment, in a comment after the review, in the Issues reader and in Running.
- New settings `limits.files` (default 20) and `limits.lines` (default 600).
- Nothing that decides whether fx stops reads the decision. No stop changes.

## Capabilities

### New Capabilities
- `review-gate`: the decision, the floors, who may raise it and where it shows.

### Modified Capabilities
- `triage`: the verdict carries the decision, and the comment shows it.
- `event-log`: the `judged` event.
- `settings`: `limits.files` and `limits.lines`.
- `bots`: the reviewer's report carries the decision.
- `ui`: the decision shows in the Issues reader, in Running and in the feed.

## Impact

`src/report.rs`, `src/log.rs`, `src/settings.rs`, `src/triage.rs`, `src/drive.rs`, `src/api.rs`, a new `src/gate.rs`, `roles/triager.md`, `roles/reviewer.md`, `skills/review-required/SKILL.md`, `skills/triage-issue/SKILL.md`, the UI under `ui/src`, `tests/fixtures/events.jsonl`, `CHANGELOG.md`. Old events and old reports without the new fields still load.
