## ADDED Requirements

### Requirement: Open issues are listed newest first

`fx issues` and bare `fx` SHALL list open issues by issue number descending, whatever each issue's standing. Each row SHALL still show its status text. The order SHALL NOT change when an issue's state changes.

#### Scenario: Newest first across states
- **WHEN** #2 needs you, #3 is running and #9 is neither, and a person runs `fx issues`
- **THEN** the table lists #9, then #3, then #2

#### Scenario: A state change keeps the place
- **WHEN** #9 gains the needs-you label
- **THEN** `fx issues` still lists #9 above #3

### Requirement: Other issue orders are unchanged

`fx issues --closed` SHALL keep listing closed issues most recently closed first, and `fx triage --all` SHALL keep triaging issues by number ascending. Neither SHALL follow the newest-first order of open issues.

#### Scenario: Closed issues keep their order
- **WHEN** #3 was closed yesterday and #9 was closed last week
- **THEN** `fx issues --closed` lists #3 before #9

#### Scenario: Triage all keeps its order
- **WHEN** #2 and #9 are waiting for triage and a person runs `fx triage --all`
- **THEN** #2 is triaged before #9
