## ADDED Requirements

### Requirement: Show the project's costs

`fx costs` SHALL print one line for each attempt recorded in `~/.factory/costs.jsonl` for the current project, ordered by time with the newest last. Each line SHALL show the issue, attempt, stage, role, model, tier, cost in US dollars, seconds and outcome. Before the last line, it SHALL print one line per issue with that issue's total, in US dollars, ordered by issue number. The last line SHALL be the total, in US dollars, of the costs on the lines shown. Estimate lines SHALL NOT be shown or counted. With no attempts recorded, it SHALL print that no costs are recorded and exit `0`. It SHALL write nothing, and piped output SHALL hold no escape codes.

#### Scenario: Attempts listed newest last
- **WHEN** the ledger holds attempts for the current project and for another project
- **THEN** `fx costs` prints one line per attempt of the current project, oldest first, and none of the other project's, and exits `0`

#### Scenario: Fields on each line
- **WHEN** `fx costs` prints an attempt
- **THEN** its line shows the issue, attempt, stage, role, model, tier, cost in US dollars, seconds and outcome

#### Scenario: Total at the end
- **WHEN** `fx costs` prints three attempts that cost $0.50, $1.25 and $0.25
- **THEN** its last line is the total, $2.00

#### Scenario: Total per issue
- **WHEN** the ledger holds two attempts for issue 7 costing $1.25 and $0.50 and one attempt for issue 9 costing $0.25
- **THEN** `fx costs` prints a line with issue 7's total, $1.75, and a line with issue 9's total, $0.25, after the attempts and before the last line

#### Scenario: Estimates ignored
- **WHEN** the ledger holds an estimate line for the current project
- **THEN** `fx costs` prints no line for it and its total does not include it

#### Scenario: Nothing recorded
- **WHEN** the ledger holds no attempts for the current project
- **THEN** `fx costs` prints that no costs are recorded, prints no total and exits `0`

#### Scenario: Listed in help
- **WHEN** a person runs `fx --help`
- **THEN** the list of subcommands includes `costs`
