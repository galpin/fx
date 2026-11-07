## ADDED Requirements

### Requirement: The judged event

After each review attempt ends with a report, factory SHALL append a `judged` event with `spec`, `spec_reason`, `human`, `human_reason` and `floors`, a list of the floor reasons that applied. The `human` SHALL be the highest of the previous current decision's, the reviewer's and the floor's. The event SHALL NOT change the change's next step.

#### Scenario: A review ends
- **WHEN** a reviewer reports `human` `none` on a diff that touches `Cargo.toml`
- **THEN** a `judged` event with `human` `merge` and `floors` holding `Cargo.toml` is appended

#### Scenario: Replaying
- **WHEN** the same events are folded with and without their `judged` events
- **THEN** the change's next step is the same
