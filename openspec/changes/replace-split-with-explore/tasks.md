## 1. Remove split

- [ ] 1.1 Delete `Phase::Split` from `src/gh.rs` (variant, `ALL`, label, colour) and `fx: split` from the label lists in `examples/eval.rs` and `tests/sandbox/mod.rs`

## 2. Triage

- [ ] 2.1 In `src/report.rs`, rename `Triage::Split` to `Explore`, replace `Verdict::sub_issues` with `reason: String` (default empty), and delete `SubIssue`
- [ ] 2.2 In `src/triage.rs`, validate `reason` (non-blank for explore, empty otherwise), map explore to `Phase::Parent`, add `explore_comment(reason)` and post it for explore; drop the split arms and the sub-issue list
- [ ] 2.3 Test in `tests/triage.rs` that an `explore` verdict leaves `fx: parent`, no `fx: needs you`, and the comment; unit-test the validation

## 3. Proposer

- [ ] 3.1 In `src/report.rs`, replace `Propose::split` with `explore: String`; in `src/drive.rs`, validate that exactly one of `proposal` and `explore` is set, and on explore post `triage::explore_comment`, `discard`, label `Phase::Parent`, and return `Ok(false)`
- [ ] 3.2 Test that a propose report with `explore` leaves `fx: parent`, the comment and a dropped change; test the validation

## 4. Prompts

- [ ] 4.1 Update `roles/triager.md`, `roles/proposer.md` and `skills/triage-issue/SKILL.md` for `explore` and `reason`; check `fx roles` shows them
- [ ] 4.2 Add a Changed/Removed line to `CHANGELOG.md`; confirm `grep -rn -i "fx: split\|Triage::Split\|Phase::Split" src roles skills tests` is empty; run `cargo test` and `cargo clippy -- -D warnings`
