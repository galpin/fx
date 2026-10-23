## MODIFIED Requirements

### Requirement: One stage label

An issue SHALL carry at most one `fx:` stage label. Setting a stage SHALL remove every other stage label in the same `gh` call. `fx: needs you` SHALL be separate from the stage and SHALL be added or removed on its own.

#### Scenario: Moving from proposing to proposed
- **WHEN** factory sets #12's stage to `proposed`
- **THEN** #12 carries `fx: proposed` and no other `fx:` stage label
