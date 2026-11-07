## 1. Types and floors

- [x] 1.1 In `src/report.rs`, add `Spec` (`yes`, `no`) and `Human` (`none`, `merge`, `full`, ordered), and the four fields on `Verdict` and `Review`; optional on read so old logs load
- [x] 1.2 Add `limits.files` (20) and `limits.lines` (600) in `src/settings.rs`, each at least 1; update the `fx settings` output
- [x] 1.3 Add `src/gate.rs`: floors from numstat lines and the limits, and `settle(prior, report, floors)`; unit tests for each floor path, each limit, and a lower reviewer value
- [x] 1.4 Run `cargo test` and `cargo clippy -- -D warnings`

## 2. Record

- [x] 2.1 Add `Event::Judged` in `src/log.rs`, the current-decision function, and a `judged` and a decision-bearing `triaged` line in `tests/fixtures/events.jsonl`
- [x] 2.2 In `src/drive.rs` `review()`, take `git diff --numstat`, settle, append `judged`; confirm `change::fold` ignores it and a test shows `Next` is the same with and without it
- [x] 2.3 Run `cargo test`

## 3. Bots

- [x] 3.1 Write `skills/review-required/SKILL.md` with criteria and examples, add it to `roles/triager.md` and `roles/reviewer.md`, extend both report schemas, and mention the fields in `skills/triage-issue/SKILL.md`
- [x] 3.2 Run `cargo test` (role and skill lookups)

## 4. Show

- [ ] 4.1 Add the decision line to the triage comment in `src/triage.rs` and post the post-review comment from `src/drive.rs`
- [ ] 4.2 Add `decision` to the issues and runs rows in `src/api.rs`
- [ ] 4.3 Show it in the Issues reader and Running, and describe `judged` in `ui/src/lib/events.ts`, with tests and Ladle sample data; run `just design-check` and `just ui-test`
- [ ] 4.4 Add a `CHANGELOG.md` line under Added, ending `(#242)`; run `cargo test`
