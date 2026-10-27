## ADDED Requirements

### Requirement: Resumed event

The log SHALL record a person resuming a failed change as `resumed { notes }`.

#### Scenario: Folding
- **WHEN** a log ends with `failed` or a lead `give_up` and then `resumed`
- **THEN** the change is no longer failed and its next step is the lead, or propose when it was never approved
