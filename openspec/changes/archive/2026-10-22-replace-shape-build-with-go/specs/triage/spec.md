## MODIFIED Requirements

### Requirement: Offer to shape

After a `ready` verdict, in a terminal, `fx triage` SHALL ask `Start it now? [y]es / [n]o` only when one issue number was given, and yes SHALL carry on as `fx go <n>`. With several issue numbers, or with `--all`, it SHALL NOT ask.

#### Scenario: Shape now
- **WHEN** triage is ready and the person answers `y`
- **THEN** factory starts the issue's change in the same command

#### Scenario: Several issues
- **WHEN** a person runs `fx triage 1 2` and both are ready
- **THEN** factory does not ask `Start it now?`

#### Scenario: All, one match
- **WHEN** a person runs `fx triage --all` and the one issue it triages is ready
- **THEN** factory does not ask `Start it now?`

### Requirement: Link to the issue

After any verdict, `fx triage` SHALL print the URL of each issue it triaged as GitHub reports it, before it offers `Start it now?`.

#### Scenario: A verdict
- **WHEN** `fx triage 9` ends with ready, needs info, split or not planned
- **THEN** the output includes `https://github.com/galpin/factory/issues/9`

#### Scenario: Ready
- **WHEN** triage is ready and offers `Start it now?`
- **THEN** the link was printed before the prompt
