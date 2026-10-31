## 1. Read old values

- [x] 1.1 Add `read_verdict` (`split` to `explore`) and use it on `Event::Triaged { verdict }` in `src/log.rs`, with `reads_verdicts_written_before_split_became_explore`
- [x] 1.2 Remove `deny_unknown_fields` from `Verdict`, `Question`, `Finding`, `Resolution`, `LeadCall` in `src/report.rs`, with a log test that unknown fields on each are ignored

## 2. Keep reports strict

- [x] 2.1 Try `serde_ignored` on `Resolution` and `LeadCall`; use it in `accept` in `src/bot.rs` if it reports their unknown keys, otherwise use the `Serialize` key-comparison fallback in design.md
- [x] 2.2 Test that an unknown field is rejected on a verdict, a question, a finding inside a `Step`, a resolution and a lead call, and that valid reports still pass

## 3. Fixtures and rule

- [x] 3.1 Build `tests/fixtures/events.jsonl` (20 shapes) and `costs.jsonl` (4 shapes) from `~/.factory`, with the append-only comment at the top of each
- [x] 3.2 Add the test in `src/log.rs` that reads every line of both through `Log` and fails on any error
- [x] 3.3 Add the rule to `AGENTS.md` and a Fixed line to `CHANGELOG.md` (#163)
- [x] 3.4 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt`
