## ADDED Requirements

### Requirement: No subcommand lists issues

`fx` with no subcommand SHALL behave exactly like `fx issues`. `fx --help` and `fx -h` SHALL still print the list of subcommands.

#### Scenario: Bare fx
- **WHEN** a person runs `fx` with no arguments in a repository
- **THEN** fx prints what `fx issues` prints and exits `0`

#### Scenario: Bare fx outside a repository
- **WHEN** a person runs `fx` with no arguments outside a git repository
- **THEN** fx prints that it must run inside a git repository and exits `1`

#### Scenario: Help
- **WHEN** a person runs `fx --help` or `fx -h`
- **THEN** fx prints the list of subcommands
