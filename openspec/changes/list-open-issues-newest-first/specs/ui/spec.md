## ADDED Requirements

### Requirement: The Backlog lists issues newest first

The issues API and the Backlog SHALL list open issues by issue number descending, whatever each issue's standing, and each issue SHALL still carry its `standing`. The queue SHALL list queued issues by issue number ascending, so the first is the next to start.

#### Scenario: Newest first in the Backlog
- **WHEN** #2 needs you and #9 does not
- **THEN** the Backlog lists #9 above #2

#### Scenario: The queue starts lowest first
- **WHEN** #4 and #7 are queued
- **THEN** the queue lists #4 first, and #4 is shown as next to start
