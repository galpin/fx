## Decisions

- **One comment function.** `triage::explore_comment(reason)` builds the comment, signed like the others; the triage path and the proposer path both call it, so the wording cannot drift.
- **Triage** maps `Triage::Explore` to `Phase::Parent` in the existing label call and posts `explore_comment` in place of the generic comment. `headline` loses its split arm.
- **Proposer** keeps `discard` (drops the change and removes its worktree, which a parent has no use for), labels `Phase::Parent` with `needs_you` false, prints `out::waiting`, and returns `Ok(false)`.
- **Validation.** `reason` is a `String` defaulting to empty, like `notes`. It must be non-blank for `explore` and empty otherwise. In the propose report, `explore` and `proposal` are exclusive and one is required. The old two-sub-issue minimum has no equivalent.
- `Gh::sub_issues` and the string-splitting `split` in `src/idea.rs` and `src/ui.rs` are unrelated and stay.
