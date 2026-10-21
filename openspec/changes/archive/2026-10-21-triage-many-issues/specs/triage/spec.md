## MODIFIED Requirements

### Requirement: fx triage

`fx triage <n>...` SHALL take one or more issue numbers. For each issue, in the order given and each number once, it SHALL run the triager on issue #n with its comments and give one verdict: `ready`, `needs info`, `split` or `not planned`, with a kind, a summary, questions, notes for the shaper, and the body in the issue format. It SHALL refuse an issue that has a live change. When an issue fails, it SHALL report the error, carry on with the remaining issues, and exit non-zero.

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

### Requirement: Offer to shape

After a `ready` verdict, in a terminal, `fx triage` SHALL ask `Shape it now? [y]es / [n]o` only when one issue number was given, and yes SHALL carry on as `fx shape <n>`. With several issue numbers it SHALL NOT ask.

#### Scenario: Shape now
- **WHEN** triage is ready and the person answers `y`
- **THEN** factory shapes the issue in the same command

#### Scenario: Several issues
- **WHEN** a person runs `fx triage 1 2` and both are ready
- **THEN** factory does not ask `Shape it now?`

### Requirement: Link to the issue

After any verdict, `fx triage` SHALL print the URL of each issue it triaged as GitHub reports it, before it offers `Shape it now?`.

#### Scenario: A verdict
- **WHEN** `fx triage 9` ends with ready, needs info, split or not planned
- **THEN** the output includes `https://github.com/galpin/factory/issues/9`

#### Scenario: Ready
- **WHEN** triage is ready and offers `Shape it now?`
- **THEN** the link was printed before the prompt
