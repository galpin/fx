## ADDED Requirements

### Requirement: The agent panel scrolls

When its content is taller than the stage, the agent panel SHALL scroll within the stage, in every mode, so no control in it is out of reach. In merge mode the panel SHALL show the "Merge as one commit?" row, with its Merge button, before the commit message.

#### Scenario: A long commit message in merge mode

- **WHEN** a change waits at `Merge?` with a commit message taller than the stage and the user clicks Merge in the panel
- **THEN** the panel shows the "Merge as one commit?" row above the message
- **AND** the wheel scrolls the panel to the end of the message

#### Scenario: Another mode on a small stage

- **WHEN** the Revise, Edit message or Drop controls open and the panel is taller than the stage
- **THEN** the panel scrolls to reach every control in it
