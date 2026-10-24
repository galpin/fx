## MODIFIED Requirements

### Requirement: The estimate

The estimate SHALL be worked out from the ledger, never by a bot. With fewer than five merged changes in the project, there SHALL be no estimate. factory SHALL work it out once, record it on the `proposed` event, and print that recorded estimate at approval. For a change whose `proposed` event recorded none, factory SHALL print no estimate line.

#### Scenario: No history
- **WHEN** a project has no merged changes
- **THEN** the approval prompt says there is no estimate yet

#### Scenario: Printed is recorded
- **WHEN** more changes merge between proposing and approval
- **THEN** the approval prompt shows the range recorded on the `proposed` event, not a new one
