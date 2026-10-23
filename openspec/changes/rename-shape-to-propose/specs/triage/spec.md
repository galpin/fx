## RENAMED Requirements

- FROM: `### Requirement: Offer to shape`
- TO: `### Requirement: Offer to propose`

## MODIFIED Requirements

### Requirement: fx triage

`fx triage <n>...` SHALL take one or more issue numbers. For each issue, in the order given and each number once, it SHALL run the triager on issue #n with its comments and give one verdict: `ready`, `needs info`, `split` or `not planned`, with a kind, a summary, questions, notes for the proposer, and the body in the issue format. It SHALL refuse an issue that has a live change. When an issue fails, it SHALL report the error, carry on with the remaining issues, and exit non-zero.

#### Scenario: A clear bug
- **WHEN** a person runs `fx triage 12` on a clear bug report
- **THEN** #12 gets `fx: ready`, the `bug` label, its body in the issue format, and a verdict comment

#### Scenario: Several issues
- **WHEN** a person runs `fx triage 1 2 3`
- **THEN** #1, #2 and #3 each get the verdict, labels, body rewrite and comment that `fx triage <n>` gives

#### Scenario: One issue fails
- **WHEN** a person runs `fx triage 1 2` and #1 has a live change
- **THEN** factory reports the error for #1, still triages #2, and exits non-zero

#### Scenario: A repeated number
- **WHEN** a person runs `fx triage 1 1`
- **THEN** #1 is triaged once

### Requirement: Offer to propose

After a `ready` verdict, in a terminal, `fx triage` SHALL ask `Start it now? [y]es / [n]o` only when one issue number was given, and yes SHALL carry on as `fx go <n>`. With several issue numbers, or with `--all`, it SHALL NOT ask. The `ready` comment SHALL say the issue is ready to propose.

#### Scenario: Propose now
- **WHEN** triage is ready and the person answers `y`
- **THEN** factory starts the issue's change in the same command

#### Scenario: Several issues
- **WHEN** a person runs `fx triage 1 2` and both are ready
- **THEN** factory does not ask `Start it now?`

#### Scenario: All, one match
- **WHEN** a person runs `fx triage --all` and the one issue it triages is ready
- **THEN** factory does not ask `Start it now?`
