## Why

When the triager finds several asks in one issue, or the proposer finds one ask too big, each posts a list of sub-issues and stops, and a person files them by hand. Explore (#140) replaces that: the issue becomes a parent and the person breaks it down in `fx ui`. The parent label and guards landed in #145.

## What Changes

- **BREAKING** Remove `Phase::Split` and the `fx: split` label. Issues already carrying it keep it; fx no longer reads or creates it.
- The triager's verdict `split` becomes `explore`, with a `reason` string in place of `sub_issues`.
- The proposer's `split` list becomes an `explore` string holding the reason, with `proposal` left empty.
- On either verdict fx labels the issue `fx: parent`, comments "**This issue is too big for one change.** {reason} Explore it in `fx ui` to break it down.", and does not add `fx: needs you`. The proposer's change is still dropped.
- Remove `SubIssue` and update the triager and proposer prompts and the triage skill.

## Capabilities

### Modified Capabilities
- `triage`: the `split` verdict becomes `explore`.
- `change`: split at proposing becomes explore at proposing.

## Impact

`src/gh.rs`, `src/report.rs`, `src/triage.rs`, `src/drive.rs`, `roles/triager.md`, `roles/proposer.md`, `skills/triage-issue/SKILL.md`, `examples/eval.rs`, `tests/sandbox/mod.rs` and the tests that send verdicts. Docs are #151.
