## ADDED Requirements

### Requirement: Drop is offered at every stop

The agent panel SHALL offer Drop on every live change that is not being driven: at Failed, at Approve, at Merge, at a checkpoint stop, while a question waits, and when the change has no stop. Drop SHALL open the inline "Throw this change away?" confirm and send nothing until it is confirmed. Confirming SHALL post `drop` to `/api/runs/:n/decide`, and the change SHALL leave the live list. The panel SHALL NOT offer Drop on a change that is being driven.

#### Scenario: Dropping at Merge
- **WHEN** a change waits at Merge and the person chooses Drop
- **THEN** the panel asks "Throw this change away?" and sends nothing yet
- **AND** confirming posts `drop` to `decide`

#### Scenario: Dropping while a question waits
- **WHEN** a change waits on a question and the person chooses Drop, then confirms
- **THEN** `drop` is posted to `decide`

#### Scenario: Dropping a change with no stop
- **WHEN** a change has no stop and is not driven
- **THEN** the panel offers Resume and Drop

#### Scenario: A driven change
- **WHEN** a command is driving the change
- **THEN** the panel offers no Drop
