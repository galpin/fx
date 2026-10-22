## ADDED Requirements

### Requirement: Print a change's worktree path

`fx path <issue>` SHALL print the path of the issue's change worktree on a single line of stdout, with no colour or other text, so a person can run `cd (fx path 12)`. It SHALL need a live change whose worktree directory exists, including a failed change, and SHALL otherwise print a message on stderr and exit `1`.

#### Scenario: Live change
- **WHEN** a person runs `fx path 12` and #12 has a live change
- **THEN** fx prints the change's worktree path and a newline on stdout, nothing else, and exits `0`

#### Scenario: Failed change
- **WHEN** a person runs `fx path 12` and #12's change has failed
- **THEN** fx prints the change's worktree path and exits `0`

#### Scenario: No live change
- **WHEN** a person runs `fx path 12` and #12 is merged, dropped or never started
- **THEN** fx prints `#12 has no change` on stderr, prints nothing on stdout and exits `1`

#### Scenario: Worktree missing
- **WHEN** a person runs `fx path 12`, #12 has a live change, and its worktree directory is missing
- **THEN** fx prints on stderr that #12's worktree is missing, prints nothing on stdout and exits `1`

#### Scenario: Listed in help
- **WHEN** a person runs `fx --help`
- **THEN** the list of subcommands includes `path`
