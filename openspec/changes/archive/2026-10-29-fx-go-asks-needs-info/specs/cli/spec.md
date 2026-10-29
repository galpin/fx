## ADDED Requirements

### Requirement: fx go asks needs info questions

`fx go` with one issue number SHALL, in a terminal, ask the questions of a `needs info` verdict as `fx triage` does, instead of ending at that verdict. Without a terminal, under `FACTORY_YES`, or with several issue numbers, it SHALL ask nothing.

#### Scenario: Needs info in a terminal
- **WHEN** a person runs `fx go 12` and triage finds it needs info
- **THEN** fx shows the questions and carries on once they are answered and the issue is ready
