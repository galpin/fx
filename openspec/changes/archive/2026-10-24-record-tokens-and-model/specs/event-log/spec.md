## MODIFIED Requirements

### Requirement: The cost ledger

Every attempt's cost SHALL also be appended, as a flat line, to `~/.factory/costs.jsonl`: time, project, issue, attempt, stage, role, agent, model, tier, US dollars, seconds, outcome and the fx build. The fx build SHALL be the commit `fx` was built from, as a short SHA with `-dirty` appended when the tree had uncommitted changes, or the package version when built without git. The same fx build SHALL be recorded on the attempt's `attempt_ended` event. When the agent reports them, the line SHALL also hold `tokens`, the input, output, cache read and cache write tokens summed over every turn of the attempt, and `model_id`, the exact model the agent ran, next to `model`, the alias asked for. When the agent reports no usage the line SHALL have no `tokens` field, and SHALL NOT hold zeros in its place. When it reports no exact model the line SHALL have no `model_id`. The matching `AttemptEnded` event SHALL hold the same `tokens` and `model_id`. The ledger SHALL be append-only and SHALL be rebuildable from the event log.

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

## ADDED Requirements

### Requirement: Lines written before tokens still load

Reading the logs SHALL accept `costs.jsonl` lines and `AttemptEnded` events written without `tokens` or `model_id`, and SHALL treat both as absent. Old lines SHALL NOT be rewritten.

#### Scenario: An old ledger
- **WHEN** `costs.jsonl` and `events.jsonl` hold lines with no `tokens` or `model_id`
- **THEN** every command reads them, and `fx issues` still sums their `usd`
