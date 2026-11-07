## Context

`score::score` returns `(Human, Score)` per change with no way back to the change. Replay needs the issue, the change's `base_sha` and its attempts' `head`s. `bot::run` records every call in the log and ledger, which a replay must not do.

## Decisions

- **Covered changes.** Scored (not `Unscored`) and with at least one non-empty `head` and a non-empty `base_sha` among the change's `attempt_ended` events. Others are counted and skipped. `score` returns the change's issue and events along with the score, so `report` and `replay` share one rule.
- **Input per attempt.** The issue text as `fx` gives a bot (`triage::issue_text_with_images`), the proposal's `proposal.md` read with `git show <head>:openspec/changes/<name>/proposal.md` (the name from the change's `proposed` event; "none" when there is none), and `git diff <base_sha>...<head>` with `git diff --numstat` run through `gate::floors`. The skill is the project's current `review-required`, resolved as the reviewer role resolves it, so an edit is picked up.
- **Calling the model.** `bot::first_model` with `acp::converse` on the reviewer role's tier, parsed as a `Review`. Nothing is appended to the log or ledger. The prompt is a small template in `roles/` style kept next to the replay; the diff and proposal are written to temp files the read-only agent opens, since diffs can be large.
- **One verdict per change: the strictest across its attempts.** `human` is the highest, `spec` is `yes` if any says so, and floors apply as in `gate::settle`. The gate never lowers `human`, and early attempts (a proposal alone) are small, so the loosest attempt would flag changes that were never loose. The per-attempt verdicts are printed so a person can see which attempt decided.
- **What the reference needs.** A change "needed more" than `none` or `merge` when its score is false safe, or right at `full`. A change that "needed no more" scores right at `none` or `merge`, or false unsafe. The skill saying `none` or `merge`, or `spec: no`, for such a change is a **false safe**. A change that needed no more where the skill says `full` is listed as a disagreement, not marked. `spec` has no outcome of its own (#243 scores `human` only), so `spec: no` is judged against the same outcome.
- **Output.** Plain text. The disagreements, one per change with the issue, the reference score, the verdict and its reason; false safes marked. After them, for each false safe a Markdown row `| <issue title> | <human or spec value the change needed> |` for the matching table in the skill. A person adds it; the replay writes no file. A last line gives the changes covered, skipped and the cost. Exit `0`. With nothing covered it says so.
- **Cost.** Before calling the model it prints how many calls it will make (one per attempt with a `head`) and asks nothing else; the person chose to run it. No sample or limit.

## Risks

- A kept `head` can be pruned by `git gc` if the ref was deleted by hand; such an attempt is skipped with a warning.
- The strictest-attempt rule can hide a loose verdict on a small attempt. The per-attempt line keeps it visible.
