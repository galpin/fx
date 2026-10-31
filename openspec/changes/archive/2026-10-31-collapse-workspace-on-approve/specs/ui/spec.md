## ADDED Requirements

### Requirement: Approving in the workspace collapses it

Clicking Approve in the workspace header SHALL send the approval and SHALL collapse the workspace to the panel at once, as the collapse button does, without waiting for the approval to finish. Other header actions SHALL not collapse the workspace on account of this requirement.

#### Scenario: Approving from the workspace

- **WHEN** a run waits at `Approve?` and the user clicks Approve in the workspace header
- **THEN** the approval is sent and the workspace collapses to the panel immediately

#### Scenario: Going on from the workspace

- **WHEN** the user clicks Go on in the workspace header
- **THEN** the decision is sent and the workspace stays open
