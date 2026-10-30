## ADDED Requirements

### Requirement: Split events

When the proposer reports a split, factory SHALL append a `split` event holding its sub-issues, each with a title and a `covers` sentence, in build order. For each sub-issue it files, factory SHALL append a `sub_filed` event holding the title and the new issue's number.

#### Scenario: Split logged
- **WHEN** the proposer splits issue #12 into two sub-issues
- **THEN** the log for #12 holds a `split` event with both before the `dropped` event
