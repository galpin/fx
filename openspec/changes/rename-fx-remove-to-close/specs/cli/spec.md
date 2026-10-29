## RENAMED Requirements

- FROM: `### Requirement: Remove an issue`
- TO: `### Requirement: Close an issue`

## MODIFIED Requirements

### Requirement: Close an issue

`fx close <issue>` SHALL ask for confirmation, then close the issue on GitHub as not planned and print that it did. It SHALL need a terminal to ask. It SHALL NOT delete the issue, and SHALL NOT drop a change. If the issue has a live change it SHALL close nothing and fail with a message to run `fx drop <issue>` first. If the issue is queued, it SHALL clear the queued label. A closed issue SHALL NOT appear in `fx issues` and SHALL appear in `fx issues --closed`. `fx remove` SHALL NOT be a command.

#### Scenario: Confirmed
- **WHEN** #7 has no live change and a person runs `fx close 7` and answers yes
- **THEN** #7 is closed as not planned on GitHub and `fx issues --closed` lists it

#### Scenario: Declined
- **WHEN** a person answers no
- **THEN** the issue stays open

#### Scenario: Live change
- **WHEN** #7 has a live change and a person runs `fx close 7`
- **THEN** the issue stays open and the error says to run `fx drop 7` first

#### Scenario: Old name
- **WHEN** a person runs `fx remove 7`
- **THEN** fx reports an unknown command and exits non-zero
