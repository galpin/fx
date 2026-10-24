## MODIFIED Requirements

### Requirement: The cost ledger

Every attempt's cost SHALL also be appended, as a flat line, to `~/.factory/costs.jsonl`: time, project, issue, attempt, stage, role, agent, model, tier, US dollars, seconds and outcome. When a proposal is recorded and the project has an estimate, factory SHALL also append one estimate line: time, project, issue and an `estimate` object with `low` and `high`, in US dollars. An estimate line SHALL NOT count as spending: per-issue cost, totals and the estimate calculation SHALL ignore it. The `Proposed` event SHALL carry the estimate. The ledger SHALL be append-only and SHALL be rebuildable from the event log.

#### Scenario: An attempt ends
- **WHEN** a bot's attempt ends
- **THEN** one line with its cost is appended to the ledger

#### Scenario: A proposal with an estimate
- **WHEN** a proposal is recorded in a project with five or more merged changes
- **THEN** one estimate line with the low and high figures is appended to the ledger, and the `Proposed` event holds the same figures

#### Scenario: A proposal without an estimate
- **WHEN** a proposal is recorded in a project with fewer than five merged changes
- **THEN** no line is appended to the ledger

#### Scenario: Totals ignore the estimate
- **WHEN** the ledger holds attempt lines and an estimate line for an issue
- **THEN** that issue's cost, the spent total and the next estimate equal what they would be without the estimate line

#### Scenario: A revised proposal
- **WHEN** a person asks for a revision and the change is proposed again
- **THEN** a second estimate line is appended and the first stays
