## ADDED Requirements

### Requirement: Report how the review gate did

`fx gate report` SHALL score the current project's recorded decisions and print one row for each `human` level, `none`, `merge` and `full`, with the decisions, how many were right, false safe and false unsafe, how many are unscored, the hit rate (right over scored) and the false-safe count. It SHALL show the hit rate as `-` when no decision at the level is scored. With no decisions recorded it SHALL print that none are recorded and exit `0`. It SHALL write nothing, call no agent, and piped output SHALL hold no escape codes. If reverts or follow-up issues cannot be read it SHALL warn and score without them.

#### Scenario: Rates per level
- **WHEN** the log holds three `merge` decisions, two scored right and one false safe
- **THEN** the `merge` row shows 3 decisions, 2 right, 1 false safe and a hit rate of 67%

#### Scenario: Nothing scored at a level
- **WHEN** every `full` decision is unscored
- **THEN** the `full` row shows its decisions and a hit rate of `-`

#### Scenario: Nothing recorded
- **WHEN** the log holds no decisions for the project
- **THEN** it prints that no decisions are recorded and exits `0`

#### Scenario: Listed in help
- **WHEN** a person runs `fx --help`
- **THEN** the list of subcommands includes `gate`
