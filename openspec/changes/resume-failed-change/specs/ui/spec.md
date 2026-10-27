## ADDED Requirements

### Requirement: A failed change can be resumed in the agent panel

The agent panel for a failed change SHALL offer Resume beside Drop. Resume SHALL open a notes field, as Revise does, and send the notes through `decide`; the server SHALL log `resumed` and drive the change.

#### Scenario: Resuming
- **WHEN** the person writes notes and confirms Resume on a failed change
- **THEN** the change is driven again and no longer shown as failed
