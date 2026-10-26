## MODIFIED Requirements

### Requirement: Triage every untriaged issue

`fx triage --all` SHALL triage every open issue that `fx issues` shows as `not triaged`, in descending issue number, newest first, each exactly as `fx triage <n>` would. It SHALL leave alone every other issue: one with a verdict, stale or not, one with a live change, one queued and one marked needs-you. It SHALL print how many issues it will triage before the first. When there are none, it SHALL say so and exit successfully. When an issue fails, it SHALL report the error, carry on and exit non-zero. `--all` SHALL NOT be combined with issue numbers, and `fx triage` with neither SHALL fail with a usage error.

#### Scenario: A backlog
- **WHEN** #1 and #3 are untriaged, #2 has a verdict and #4 has a live change, and a person runs `fx triage --all`
- **THEN** #3 is triaged before #1, each gets the verdict, labels, body rewrite, comment and link that `fx triage <n>` gives, and #2 and #4 are unchanged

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
