## ADDED Requirements

### Requirement: The proposed event records the estimate

The `proposed` event SHALL record the estimate shown at proposing. A range SHALL hold `low`, `high` and the method that made it. When there is no estimate yet, the event SHALL record that explicitly, with the method. A `proposed` or `shaped` event without the field SHALL still load, and SHALL be read as having no estimate recorded, not as having no estimate yet. The cost ledger SHALL NOT change.

#### Scenario: An estimate
- **WHEN** a project has five or more merged changes and a change is proposed
- **THEN** the `proposed` event holds `low`, `high` and the method `median of last 10 merged`

#### Scenario: No estimate yet
- **WHEN** a project has fewer than five merged changes and a change is proposed
- **THEN** the `proposed` event records that there was no estimate, which differs from a missing field

#### Scenario: An older event
- **WHEN** the log holds a `proposed` or `shaped` event with no estimate field
- **THEN** it loads, and its estimate reads as not recorded
