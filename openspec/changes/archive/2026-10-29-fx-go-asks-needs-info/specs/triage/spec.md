## ADDED Requirements

### Requirement: fx go answers needs info questions

When `fx go <n>` triages an issue and the verdict is `needs info` with questions, in a terminal, it SHALL ask them exactly as `fx triage` does, only when one issue number was given. When every question is answered it SHALL post the answers as one comment, triage the issue again, and, if the verdict is now `ready`, carry on with the change in the same command. A new `needs info` verdict SHALL ask again. Choosing **later** SHALL end the command with the verdict as triage set it. With several issue numbers, under `FACTORY_YES`, or without a terminal, it SHALL NOT ask.

#### Scenario: Answers make the issue ready
- **WHEN** `fx go 12` finds the issue needs info and the person answers every question, and triage is then ready
- **THEN** fx posts one unsigned comment, and starts the change without a second `fx go`

#### Scenario: Later
- **WHEN** the person chooses later at any prompt of `fx go 12`
- **THEN** fx posts nothing, starts no change, and the issue stays needs info

#### Scenario: Unattended
- **WHEN** `fx go 12` finds needs info without a terminal, under `FACTORY_YES`, or `fx go 12 13` does
- **THEN** fx asks nothing and stops as before
