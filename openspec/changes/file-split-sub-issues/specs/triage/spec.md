## MODIFIED Requirements

### Requirement: What triage writes

Triage SHALL write to the issue only when its verdict is complete: the body, the title when the verdict carries a new one, the kind label, one stage label, and one comment. A verdict SHALL carry a new title only when the reporter's is unclear, misleading or too vague. The new title SHALL say in plain words what the issue is about and SHALL NOT guess a cause. A verdict without a title SHALL leave the title unchanged, and a title that is empty SHALL be rejected as an invalid report. `split` SHALL comment with the proposed sub-issues; `not planned` SHALL add `duplicate` or `wontfix` and leave the issue open. Triage SHALL NOT file issues on its own: after a `split` verdict for a single issue number, `fx triage` SHALL ask `File N sub-issues? [y]es / [n]o`, listing `no` first so an unattended run files nothing, and only yes SHALL file them as `fx split` does. `--all` SHALL NOT ask.

#### Scenario: Interrupted
- **WHEN** a person presses Ctrl-C during triage
- **THEN** the issue on GitHub is unchanged, its title included

#### Scenario: Split offered
- **WHEN** `fx triage 12` ends in `split` with three sub-issues and the person answers yes
- **THEN** three sub-issues of #12 are filed

#### Scenario: Split not offered
- **WHEN** `fx triage --all` ends an issue in `split`, or stdin is not a terminal
- **THEN** nothing is filed

#### Scenario: A verdict with a title
- **WHEN** the verdict carries a new title
- **THEN** the issue's title is set to it along with the body

#### Scenario: A verdict without a title
- **WHEN** the verdict carries no title
- **THEN** the issue's title is unchanged

#### Scenario: An empty title
- **WHEN** the report carries a blank title
- **THEN** the report is rejected and nothing is written to the issue

