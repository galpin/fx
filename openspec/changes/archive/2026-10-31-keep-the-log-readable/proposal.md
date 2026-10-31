## Why

Since #146, every `fx` command that reads `~/.factory/events.jsonl` fails on a log written before it. The log stores the strict `Verdict` type, which rejects the removed `sub_issues` field and the removed state `split`. The log and ledger are append-only and read back forever, so a change to `fx` must never make an earlier line unreadable.

## What Changes

- Read a logged verdict's old state `split` as `explore` and ignore `sub_issues` (`read_verdict` in `src/log.rs`).
- Drop `deny_unknown_fields` from the report types the log stores: `Verdict`, `Question`, `Finding`, `Resolution`, `LeadCall`. The log ignores unknown fields on them.
- Keep bot reports strict where they are parsed (`accept` in `src/bot.rs`): a report with an unknown field, at any depth, is rejected with the same message as today.
- Add `tests/fixtures/events.jsonl` and `tests/fixtures/costs.jsonl`, one line per shape in the current log (20 event shapes over 16 types, 4 ledger shapes), and a test that reads every line through `Log`.
- Add the append-only rule to `AGENTS.md`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `event-log`: the log and ledger stay readable across `fx` versions, with a golden fixture of every shape.
- `bots`: reports stay strict about unknown fields even though their types are lenient.

## Impact

- `src/report.rs`, `src/log.rs`, `src/bot.rs`, `AGENTS.md`, `CHANGELOG.md`, new `tests/fixtures/`.
- Possibly one new dependency, `serde_ignored` (see design).
