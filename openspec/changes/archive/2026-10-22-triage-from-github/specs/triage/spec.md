## ADDED Requirements

### Requirement: A verdict read from GitHub

When the local log holds no verdict for an issue, factory SHALL treat the issue as triaged if GitHub shows one: the body starts with the `fx:issue` marker, or the issue carries an `fx:` phase label, `duplicate` or `wontfix`. `fx issues` SHALL NOT show such an issue as `not triaged`, and `fx triage --all` SHALL leave it alone. Such a verdict has no recorded basis, so factory SHALL NOT mark it stale. A verdict in the log SHALL take precedence.

#### Scenario: A second computer
- **WHEN** #12 was triaged ready on another computer, so it has the marker body and `fx: ready`, and the log here is empty
- **THEN** `fx issues` does not show #12 as `not triaged`, and `fx triage --all` does not triage it

#### Scenario: Not planned
- **WHEN** an issue with no log carries `wontfix` and no marker body
- **THEN** `fx issues` does not show it as `not triaged`

#### Scenario: Never triaged
- **WHEN** an issue has no marker body, no `fx:` phase label, no `duplicate` or `wontfix`, and no log
- **THEN** `fx issues` shows it as `not triaged`

#### Scenario: Edited after triage elsewhere
- **WHEN** the reporter edits the body of such an issue with no log
- **THEN** `fx issues` shows no status for it, because there is no basis to compare
