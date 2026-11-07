## ADDED Requirements

### Requirement: The reviewer judges spec and human

The reviewer's report SHALL carry `spec`, `human` and a reason for each, judged against the diff. A report without them SHALL be rejected as invalid. The reviewer MAY raise `human` above the triager's, and a lower value SHALL be ignored.

#### Scenario: A report without a decision
- **WHEN** the reviewer's report has a summary and findings only
- **THEN** the report is not accepted and the bot is asked to reply again
