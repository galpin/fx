# review-gate Specification

## Purpose
TBD - created by archiving change review-gate-shadow-mode. Update Purpose after archive.

## Requirements

### Requirement: The decision

For each change factory SHALL hold a decision of `spec`, `yes` or `no`, whether the change needs an OpenSpec proposal, and `human`, `none`, `merge` or `full`, how much human review it needs, each with a reason. The bundled `review-required` skill SHALL define the criteria and give examples. `spec` SHALL be `no` for copy, styling, docs and small fixes that change no spec'd behaviour. The current decision SHALL be the latest `judged` event for the issue, else the decision in its latest triage verdict, else none.

#### Scenario: Only triage has decided
- **WHEN** an issue has a triage verdict with `human` of `merge` and no `judged` event
- **THEN** its current decision is the verdict's

#### Scenario: The review has decided
- **WHEN** a `judged` event follows the verdict
- **THEN** the current decision is the `judged` event's

### Requirement: Floors

After a review factory SHALL compute, from `git diff --numstat` of the branch against its base, the floors that apply, and a change SHALL be at least `merge` when it touches a path starting with `openspec/specs/` or `.github/`, a file named `Cargo.toml` or `package.json` at any depth, or a path containing `auth` in any case, or changes more than `limits.files` files or `limits.lines` lines (added plus removed). The recorded `human` SHALL be the highest of the triager's, the reviewer's and the floor, in the order `none`, `merge`, `full`. A bot SHALL NOT be able to lower it.

#### Scenario: A floor path with a bot saying none
- **WHEN** the diff touches `.github/workflows/ci.yml` and the reviewer reports `human` of `none`
- **THEN** the `judged` event has `human` of at least `merge` and lists the path under `floors`

#### Scenario: Over the line limit
- **WHEN** the diff changes 601 lines with the default limits
- **THEN** `human` is at least `merge` and `floors` names the line limit

#### Scenario: Reviewer lower than triage
- **WHEN** triage said `full` and the reviewer reports `none`
- **THEN** the `judged` event has `human` of `full`

#### Scenario: Reviewer higher than triage
- **WHEN** triage said `none` and the reviewer reports `merge`
- **THEN** the `judged` event has `human` of `merge`

#### Scenario: No floor and no bot objection
- **WHEN** the diff touches only `src/ui.rs` in a few lines and both bots say `none`
- **THEN** `human` is `none` and `floors` is empty

### Requirement: Shadow mode

Nothing that decides whether factory stops for the person, or what step runs next, SHALL read the decision. A run SHALL stop at the same points, and in the same order, whatever the decision.

#### Scenario: A decision of none
- **WHEN** the current decision has `human` of `none` and `spec` of `no`
- **THEN** factory still stops for approval, any checkpoint and the merge as before

### Requirement: Where the decision shows

The triage comment SHALL state the decision's `spec`, `human` and reasons. After a review factory SHALL comment on the issue with the current decision and its floors. The Issues reader and Running SHALL show the current `spec`, `human` and reasons.

#### Scenario: Triage comment
- **WHEN** triage gives `ready` with `spec` of `no`
- **THEN** the comment holds a line with `spec: no`, `human` and each reason

#### Scenario: After review
- **WHEN** a review ends and a `judged` event is recorded
- **THEN** one signed comment on the issue states the recorded `spec`, `human`, reasons and floors
