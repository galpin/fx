## ADDED Requirements

### Requirement: The explorer

The `explorer` role SHALL be read-only, run at the standard tier, and have the skills `openspec-explore`, `blast-radius`, `principle-sequence-verifiable-units` and `triage-issue`. Its prompt SHALL give it the parent's title and body, the filed sub-issues with their states, the Later lines and the current drafts, and tell it to read the code and talk the issue through, to change the breakdown only through actions, to keep each sub-issue to one change ordered so each can be verified alone, and not to write OpenSpec changes or files. Its replies SHALL end with actions, not a report, and a reply without valid actions SHALL NOT be retried or end the attempt.

#### Scenario: Listed
- **WHEN** `fx roles` runs
- **THEN** it lists the explorer with its skills

#### Scenario: No report
- **WHEN** an explorer reply has no json block
- **THEN** the session continues and the next prompt names the problem
