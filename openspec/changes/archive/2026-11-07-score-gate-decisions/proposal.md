## Why

The review gate records a `human` decision (`none`, `merge` or `full`) for each change but never learns whether it was right. Without a score there is no evidence for when the gate can stop asking (#238).

## What Changes

- New command `fx gate report` scores every change that has a recorded decision from the event log and prints, for each `human` level, the decisions, how many were right, false safe and false unsafe, how many are unscored, the hit rate and the false-safe count.
- Scoring rule: a change the person revised, asked for changes on or dropped is a false safe if the decision was `none` or `merge`; one the person approved unchanged is right for `none` or `merge` once it merged, and a false unsafe for `full`.
- A revert commit on the base branch, or a follow-up bug issue, whose text names the change's issue or pull request number within 14 days of the decision turns a right `none` or `merge` into a false safe.
- Revert commits and follow-up issues are read from `git` and `gh` when the report runs. No event, field or setting is added, and nothing reads the scores.

## Impact

- Specs: `review-gate` (scoring), `cli` (`fx gate report`).
- Code: new `src/score.rs`; `src/main.rs`; small reads in `src/git.rs` or `src/gh.rs` if needed; `docs/concepts.md`, `CHANGELOG.md`.
- Out of scope: changing the decision, acting on scores, recording decisions (#242).
