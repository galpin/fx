## ADDED Requirements

### Requirement: Link to the issue

After any verdict, `fx triage <n>` SHALL print the URL of issue #n as GitHub reports it, before it offers `Shape it now?`.

#### Scenario: A verdict
- **WHEN** `fx triage 9` ends with ready, needs info, split or not planned
- **THEN** the output includes `https://github.com/galpin/factory/issues/9`

#### Scenario: Ready
- **WHEN** triage is ready and offers `Shape it now?`
- **THEN** the link was printed before the prompt
