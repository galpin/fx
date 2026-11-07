## ADDED Requirements

### Requirement: Triage decides spec and human

A `ready` or `needs info` verdict SHALL carry `spec`, `human` and a non-blank reason for each (`spec_reason`, `human_reason`), as defined by the `review-required` skill. A verdict that lacks any of them SHALL be rejected as an invalid report. A verdict logged before this requirement, without them, SHALL still load. Triage SHALL apply no floors, as it has no diff.

#### Scenario: A decision in the verdict
- **WHEN** the triager reports `ready` with `spec` `no`, `human` `none` and a reason for each
- **THEN** the logged `triaged` event holds all four

#### Scenario: A missing reason
- **WHEN** the report has `human` and a blank `human_reason`
- **THEN** the report is rejected

#### Scenario: An old verdict
- **WHEN** the log holds a `triaged` event with no decision
- **THEN** it loads and its issue has no current decision
