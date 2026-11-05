## ADDED Requirements

### Requirement: A driven stop says why it has no buttons

While a change is being driven and has a stop (ask, approve or merge), the agent panel SHALL show a muted line, "Waiting for an answer in the terminal (fx go)", where its buttons would be, and the workspace footer SHALL show the same line where its main action would be. Neither SHALL show buttons. A driven change with no stop SHALL show no line. When the change is no longer driven, the buttons SHALL appear as before.

#### Scenario: Driven at a stop in the agent panel
- **WHEN** a change is driven and its stop is ask, approve or merge
- **THEN** the panel shows the muted line and no buttons

#### Scenario: Driven at a stop in the workspace
- **WHEN** a change is driven and has a stop
- **THEN** the workspace footer shows the muted line in place of the main action button

#### Scenario: Driven with no stop
- **WHEN** a change is driven and has no stop
- **THEN** no line is shown

#### Scenario: The driver lets go
- **WHEN** the change stops being driven
- **THEN** the buttons appear as before and the line goes
