## ADDED Requirements

### Requirement: Close an issue as not planned

Factory SHALL close a removed issue with `gh issue close --reason "not planned"` and SHALL NOT delete it.

#### Scenario: Closed, not deleted
- **WHEN** an issue is removed
- **THEN** it remains on GitHub in the closed state
