# event-log Specification

## Purpose
TBD - created by archiving change add-foundation. Update Purpose after archive.

## Requirements

### Requirement: One event log

factory SHALL append every event to `~/.factory/events.jsonl`, one JSON object per line, for every project. Each event SHALL carry its time, its project as `owner/name`, its issue number, and its type. Events SHALL never be edited or removed.

#### Scenario: Two projects
- **WHEN** factory triages an issue in two repositories
- **THEN** both events are lines in the same file, each naming its project

### Requirement: The log is the source of truth

All of factory's state about a change SHALL be a fold of the events that name its project and issue. There SHALL be no other store of state.

#### Scenario: Resuming in another process
- **WHEN** one `fx` process stops and another starts on the same change
- **THEN** the second sees everything the first recorded

### Requirement: Safe appends

Each append SHALL write one whole line while holding an exclusive lock on the file, so several `fx` processes can append at once.

#### Scenario: Parallel appends
- **WHEN** two processes append at the same time
- **THEN** every line in the file is a whole event

### Requirement: The cost ledger

Every attempt's cost SHALL also be appended, as a flat line, to `~/.factory/costs.jsonl`: time, project, issue, attempt, stage, role, agent, model, tier, US dollars, seconds and outcome. The ledger SHALL be append-only and SHALL be rebuildable from the event log.

#### Scenario: An attempt ends
- **WHEN** a bot's attempt ends
- **THEN** one line with its cost is appended to the ledger

### Requirement: Lines written before the rename still load

Reading the logs SHALL accept the event type `shaped`, the stage `shape` and the role `shaper` in lines already written, as `proposed`, `propose` and `proposer`. New lines SHALL use the new names. Settings SHALL NOT accept `shaper`.

#### Scenario: An old log
- **WHEN** `events.jsonl` holds a `shaped` event and an attempt with stage `shape` and role `shaper`, and `costs.jsonl` holds the same stage and role
- **THEN** the change loads as proposed, and no command fails on those lines

### Requirement: The proposed event records the estimate

The `proposed` event SHALL record the estimate shown at proposing. A range SHALL hold `low`, `high` and the method that made it. When there is no estimate yet, the event SHALL record that explicitly, with the method. A `proposed` or `shaped` event without the field SHALL still load, and SHALL be read as having no estimate recorded, not as having no estimate yet. The cost ledger SHALL NOT change.

#### Scenario: An estimate
- **WHEN** a project has five or more merged changes and a change is proposed
- **THEN** the `proposed` event holds `low`, `high` and the method `median of last 10 merged`

#### Scenario: No estimate yet
- **WHEN** a project has fewer than five merged changes and a change is proposed
- **THEN** the `proposed` event records that there was no estimate, which differs from a missing field

#### Scenario: An older event
- **WHEN** the log holds a `proposed` or `shaped` event with no estimate field
- **THEN** it loads, and its estimate reads as not recorded
