## MODIFIED Requirements

### Requirement: Offer to shape

After a `ready` verdict, in a terminal, `fx triage` SHALL ask `Shape it now? [y]es / [n]o` only when one issue number was given, and yes SHALL carry on as `fx shape <n>`. With several issue numbers, or with `--all`, it SHALL NOT ask.

#### Scenario: Shape now
- **WHEN** triage is ready and the person answers `y`
- **THEN** factory shapes the issue in the same command

#### Scenario: Several issues
- **WHEN** a person runs `fx triage 1 2` and both are ready
- **THEN** factory does not ask `Shape it now?`

#### Scenario: All, one match
- **WHEN** a person runs `fx triage --all` and the one issue it triages is ready
- **THEN** factory does not ask `Shape it now?`

## ADDED Requirements

### Requirement: Triage every untriaged issue

`fx triage --all` SHALL triage every open issue that `fx issues` shows as `not triaged`, in ascending issue number, each exactly as `fx triage <n>` would. It SHALL leave alone every other issue: one with a verdict, stale or not, one with a live change, one queued and one marked needs-you. It SHALL print how many issues it will triage before the first. When there are none, it SHALL say so and exit successfully. When an issue fails, it SHALL report the error, carry on and exit non-zero. `--all` SHALL NOT be combined with issue numbers, and `fx triage` with neither SHALL fail with a usage error.

#### Scenario: A backlog
- **WHEN** #1 and #3 are untriaged, #2 has a verdict and #4 has a live change, and a person runs `fx triage --all`
- **THEN** #1 and #3 each get the verdict, labels, body rewrite, comment and link that `fx triage <n>` gives, and #2 and #4 are unchanged

#### Scenario: A stale verdict
- **WHEN** #5's verdict is stale and a person runs `fx triage --all`
- **THEN** #5 is not triaged

#### Scenario: Nothing to triage
- **WHEN** every open issue has a verdict or a change and a person runs `fx triage --all`
- **THEN** factory says there is nothing to triage and exits successfully

#### Scenario: Numbers with --all
- **WHEN** a person runs `fx triage --all 12`
- **THEN** factory fails with a usage error and triages nothing

#### Scenario: Neither
- **WHEN** a person runs `fx triage`
- **THEN** factory fails with a usage error that names `--all` and issue numbers
