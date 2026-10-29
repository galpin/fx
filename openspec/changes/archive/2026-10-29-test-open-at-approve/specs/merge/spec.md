## ADDED Requirements

### Requirement: Open repeats the Approve question

Choosing `[o]pen` at `Approve?` SHALL open the pull request and ask `Approve?` again with its original choices, recording no event.

#### Scenario: Open, then answer at Approve?
- **WHEN** fx asks `Approve?` for a change with a pull request and the person answers `o`, then `l`
- **THEN** `gh pr view <url> --web` runs once, `Approve?` is asked a second time, the second answer is taken and no event is recorded
