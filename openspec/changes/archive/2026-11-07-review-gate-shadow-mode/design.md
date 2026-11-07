## Context

Triage runs before a change exists and sees no diff. The reviewer runs on the built branch. `Triaged` already stores the whole verdict, and change state is a fold of events, so no second store is needed.

## Decisions

- **Triage adds no new event.** Its decision is in the `triaged` event's verdict, with `spec`, `human` and a reason for each. All four fields are optional when read, so old verdicts load; the triager must supply them (the report is rejected without them). Triage applies no floors, as it has no diff.
- **One new event, `judged`,** written by fx after the review attempt ends: `spec`, `spec_reason`, `human`, `human_reason` and `floors` (the floor reasons, such as `openspec/specs/triage/spec.md`, empty when none). `human` is `max(triage, reviewer, floor)` with `none < merge < full`, so a lower reviewer value is ignored and a bot's `none` cannot beat a floor. `spec` is the reviewer's. When the triage verdict has no decision (an old one), the prior is `none`.
- **The current decision** is one function in `log.rs`: the latest `judged` event for the issue, else the latest `triaged` verdict's decision, else none. The API, the comments and the UI all call it. A new change's earlier `judged` stays current until the next review.
- **Floors live in `src/gate.rs`**, a pure function over `git diff --numstat <base>...HEAD`: path rules and the two counts. Paths: starts with `openspec/specs/`, starts with `.github/`, file name is `Cargo.toml` or `package.json` at any depth, or the lowercased path contains `auth`. Over-matching `auth` (such as `author`) only raises `human`, so a loose match is safe. Lines are added plus removed; a binary file counts as one file and no lines.
- **Defaults.** 20 files and 600 lines are above a typical single change here and below a sweep. They are settings because the issue leaves them open.
- **Shadow mode.** `change::fold`, `Next` and the stops do not read the decision. A test shows the same events give the same `Next` with and without `judged` events.
- **Comments.** Triage adds one line to its comment. After the review, drive posts one signed comment with the judged decision, so the issue shows the current value. A failed comment is reported and does not stop the run.
- **UI.** `GET /api/issues` and `GET /api/runs` rows carry `decision` (null when none). The reader and the Running card show `spec`, `human` and reasons in the existing text styles; follow the `design-language` skill. The feed describes `judged`.

## Risks

- A bot ignoring the skill gives poor decisions. That is what shadow mode is for; the log lets people compare.
- Reviewer findings send the change back through fixes and a second review, so `judged` can appear more than once. The latest wins and each is kept in the log; the raise-only rule uses the previous current decision, so `human` never falls across reviews.
