## MODIFIED Requirements

### Requirement: The cost ledger

Every attempt's cost SHALL also be appended, as a flat line, to `~/.factory/costs.jsonl`: time, project, issue, attempt, stage, role, agent, model, tier, US dollars, seconds, outcome and the fx build. The fx build SHALL be the commit `fx` was built from, as a short SHA with `-dirty` appended when the tree had uncommitted changes, or the package version when built without git. The ledger SHALL be append-only and SHALL be rebuildable from the event log. The same fx build SHALL be recorded on the attempt's `attempt_ended` event.

#### Scenario: An attempt ends
- **WHEN** a bot's attempt ends
- **THEN** one line with its cost and the fx build is appended to the ledger
- **AND** the attempt's `attempt_ended` event carries the same fx build

#### Scenario: Built without git
- **WHEN** `fx` is built from a source tree with no `.git`
- **THEN** its fx build is the package version

## ADDED Requirements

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
