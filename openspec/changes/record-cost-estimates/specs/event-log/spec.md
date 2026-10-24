## MODIFIED Requirements

### Requirement: The cost ledger

Every attempt's cost SHALL also be appended, as a flat line, to `~/.factory/costs.jsonl`: time, project, issue, attempt, stage, role, agent, model, tier, US dollars, seconds, outcome and the fx build. The fx build SHALL be the commit `fx` was built from, as a short SHA with `-dirty` appended when the tree had uncommitted changes, or the package version when built without git. The same fx build SHALL be recorded on the attempt's `attempt_ended` event. When the agent reports them, the line SHALL also hold `tokens`, the input, output, cache read and cache write tokens summed over every turn of the attempt, and `model_id`, the exact model the agent ran, next to `model`, the alias asked for. When the agent reports no usage the line SHALL have no `tokens` field, and SHALL NOT hold zeros in its place. When it reports no exact model the line SHALL have no `model_id`. The matching `AttemptEnded` event SHALL hold the same `tokens` and `model_id`. When a proposal is recorded and its estimate is a range, factory SHALL also append one estimate line: time, project, issue and an `estimate` object with `low` and `high`, in US dollars. An estimate line SHALL NOT count as spending: per-issue cost, totals and the estimate calculation SHALL ignore it. The ledger SHALL be append-only and SHALL be rebuildable from the event log.

#### Scenario: An attempt ends
- **WHEN** a bot's attempt ends
- **THEN** one line with its cost and the fx build is appended to the ledger
- **AND** the attempt's `attempt_ended` event carries the same fx build

#### Scenario: Built without git
- **WHEN** `fx` is built from a source tree with no `.git`
- **THEN** its fx build is the package version

#### Scenario: An agent reports usage
- **WHEN** an attempt ends and its agent reported usage
- **THEN** the ledger line and the `AttemptEnded` event both hold `tokens` with input, output, cache read and cache write

#### Scenario: An attempt has several turns
- **WHEN** an attempt takes two turns and the agent reports usage for each
- **THEN** each count in `tokens` is the sum over both turns

#### Scenario: An agent reports no usage
- **WHEN** an attempt ends and its agent reported no usage
- **THEN** neither the ledger line nor the event has a `tokens` field

#### Scenario: The agent reports its model
- **WHEN** an attempt ends and the agent named the model it ran
- **THEN** the line and the event hold that name as `model_id` and keep the requested alias as `model`

#### Scenario: A proposal with an estimate
- **WHEN** a proposal is recorded in a project with five or more merged changes
- **THEN** one estimate line with the low and high figures is appended to the ledger, and the `proposed` event holds the same range

#### Scenario: A proposal without an estimate
- **WHEN** a proposal is recorded in a project with fewer than five merged changes
- **THEN** no line is appended to the ledger

#### Scenario: Totals ignore the estimate
- **WHEN** the ledger holds attempt lines and an estimate line for an issue
- **THEN** that issue's cost, the spent total and the next estimate equal what they would be without the estimate line

#### Scenario: A revised proposal
- **WHEN** a person asks for a revision and the change is proposed again
- **THEN** a second estimate line is appended and the first stays

### Requirement: The proposed event records the estimate

The `proposed` event SHALL record the estimate shown at proposing. A range SHALL hold `low`, `high` and the method that made it. When there is no estimate yet, the event SHALL record that explicitly, with the method. A `proposed` or `shaped` event without the field SHALL still load, and SHALL be read as having no estimate recorded, not as having no estimate yet. A range SHALL also be written to the cost ledger as an estimate line; no estimate yet SHALL write none.

#### Scenario: An estimate
- **WHEN** a project has five or more merged changes and a change is proposed
- **THEN** the `proposed` event holds `low`, `high` and the method `median of last 10 merged`

#### Scenario: No estimate yet
- **WHEN** a project has fewer than five merged changes and a change is proposed
- **THEN** the `proposed` event records that there was no estimate, which differs from a missing field

#### Scenario: An older event
- **WHEN** the log holds a `proposed` or `shaped` event with no estimate field
- **THEN** it loads, and its estimate reads as not recorded
