## ADDED Requirements

### Requirement: Transcript path is shown at start

When a bot run starts, fx SHALL print the path of the transcript that run writes to, dimmed and alone on one line, directly after the step line.

#### Scenario: A bot starts
- **WHEN** fx starts a bot and has printed its step line
- **THEN** the next line is the dimmed path of that bot's transcript file
