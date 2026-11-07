## ADDED Requirements

### Requirement: Replaying the review-required skill

Factory SHALL replay the review-required skill over past changes when the person runs `fx gate replay`, and never otherwise. It SHALL cover each change that #243's scoring scores (not unscored) and that has a `head` on at least one `attempt_ended` event and a `base_sha`, and SHALL skip the rest. For each attempt with a `head` it SHALL give the skill the issue text, the change's proposal as of that `head`, and the diff from `base_sha` to the `head`, and take a `spec` and `human` reading. A change's replayed verdict SHALL be the strictest of its attempts: the highest `human`, and `spec` of `yes` if any attempt says so. A change needed more than `none` or `merge` when its score is false safe, or right at `full`. A replayed verdict of `none` or `merge`, or `spec` of `no`, for such a change SHALL be a false safe. A replayed `full` for a change scored false unsafe, or right at `none` or `merge`, SHALL be listed as a disagreement and not as a false safe. The replay SHALL write nothing to the event log or ledger.

#### Scenario: Skill looser than the outcome
- **WHEN** a change was revised after a `merge` decision and the replay reads `none` for its attempts
- **THEN** the replay lists it as a false safe

#### Scenario: Spec read as no
- **WHEN** a change scored right at `full` and the replay reads `spec: no` and `human: full`
- **THEN** the replay lists it as a false safe

#### Scenario: Skill stricter than the outcome
- **WHEN** a change scored right at `merge` and the replay reads `full`
- **THEN** the replay lists it as a disagreement and does not mark it a false safe

#### Scenario: Strictest attempt wins
- **WHEN** a change's first attempt reads `none` and its second reads `full`
- **THEN** the change's replayed `human` is `full`

#### Scenario: Not covered
- **WHEN** a change is unscored, or none of its attempts has a `head`
- **THEN** the replay skips it and does not call the skill for it

#### Scenario: The reference is the score
- **WHEN** a right `none` change is named by a revert within 14 days
- **THEN** the replay treats it as a false safe change that needed more, as `fx gate report` does
