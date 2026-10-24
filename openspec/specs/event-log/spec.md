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

Every attempt's cost SHALL also be appended, as a flat line, to `~/.factory/costs.jsonl`: time, project, issue, attempt, stage, role, agent, model, tier, US dollars, seconds, outcome and the fx build. The fx build SHALL be the commit `fx` was built from, as a short SHA with `-dirty` appended when the tree had uncommitted changes, or the package version when built without git. The ledger SHALL be append-only and SHALL be rebuildable from the event log. The same fx build SHALL be recorded on the attempt's `attempt_ended` event.

#### Scenario: An attempt ends
- **WHEN** a bot's attempt ends
- **THEN** one line with its cost and the fx build is appended to the ledger
- **AND** the attempt's `attempt_ended` event carries the same fx build

#### Scenario: Built without git
- **WHEN** `fx` is built from a source tree with no `.git`
- **THEN** its fx build is the package version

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

### Requirement: A change records the commit it started from

The `started` event SHALL record the full SHA the change's worktree was made from, beside the base branch name. It SHALL be read before the worktree is created. It SHALL be recorded once per change, on that event, and not on cost lines.

#### Scenario: A change starts
- **WHEN** a change starts from the branch `main`
- **THEN** its `started` event holds the branch name `main` and the SHA `main` pointed at when the worktree was made

### Requirement: Lines written before the fx build was recorded still load

Reading the logs SHALL accept a `started` event without the base SHA, an `attempt_ended` event without the fx build, and a ledger line without the fx build. Each SHALL read as empty.

#### Scenario: An old log
- **WHEN** `events.jsonl` holds a `started` and an `attempt_ended` without the new fields, and `costs.jsonl` holds a line without the fx build
- **THEN** the change loads and no command fails on those lines
