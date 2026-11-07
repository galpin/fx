## ADDED Requirements

### Requirement: Scoring a decision

Factory SHALL score the current decision of each change that has one from the change's events. A change the person revised, resumed or dropped SHALL score a false safe when `human` is `none` or `merge`, and right when `full`. A change approved by the person unchanged, with no revision or resumption, SHALL score right when `human` is `none` or `merge` and it merged, and a false unsafe when `human` is `full`. A change with an automatic approval only, or with no approval, revision or drop, SHALL be unscored. A revert commit on the base branch, or a follow-up issue labelled `bug`, that names the change's issue or pull request number as `#<number>` and dates from within 14 days after the decision, SHALL turn a right `none` or `merge` into a false safe. Scoring SHALL NOT change what factory does.

#### Scenario: Merge decision approved and merged
- **WHEN** a change's decision is `merge`, the person approved without revising, and it merged
- **THEN** it scores right

#### Scenario: None decision revised
- **WHEN** a change's decision is `none` and the log holds a `revised` event
- **THEN** it scores a false safe

#### Scenario: Full decision approved unchanged
- **WHEN** a change's decision is `full` and the person approved without revising
- **THEN** it scores a false unsafe

#### Scenario: Dropped after none
- **WHEN** a change's decision is `none` and it was dropped
- **THEN** it scores a false safe

#### Scenario: Revert within the window
- **WHEN** a right `none` change has a commit `Revert "feat: x (#251)"` made 3 days after the decision, and 251 is its pull request
- **THEN** it scores a false safe

#### Scenario: Revert outside the window or naming another number
- **WHEN** the revert is 15 days after the decision, or names `#2510`
- **THEN** the change stays right

#### Scenario: Follow-up issue
- **WHEN** a `bug` issue created 2 days after the decision names the change's issue number
- **THEN** a right `merge` change scores a false safe

#### Scenario: No outcome yet
- **WHEN** a change has a decision, an automatic approval and no revision or merge
- **THEN** it is unscored
