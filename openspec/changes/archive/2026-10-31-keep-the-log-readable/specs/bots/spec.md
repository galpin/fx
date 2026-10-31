## ADDED Requirements

### Requirement: Reports reject unknown fields

A bot's report SHALL be rejected, at any depth, when it holds a field its type does not have, even for types the log also stores and reads leniently. The message SHALL name the field as before.

#### Scenario: A verdict with a stray field
- **WHEN** the triager's report holds a field `Verdict` does not have
- **THEN** the report is not accepted and the bot is asked to reply again

#### Scenario: A stray field in a nested finding or resolution
- **WHEN** a reviewer's finding, or a builder's resolution, holds an unknown field
- **THEN** the report is not accepted
