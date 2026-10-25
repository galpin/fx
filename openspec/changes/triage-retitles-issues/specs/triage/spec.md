## MODIFIED Requirements

### Requirement: The issue format

factory SHALL own one body format per kind, defined in its `triage-issue` skill, starting with the marker `<!-- fx:issue v1 <kind> -->`. Triage SHALL rewrite every `ready` or `needs info` issue into it, keeping every fact and inventing none, and SHALL keep the reporter's original text unchanged in a collapsed **Original issue** section at the end. When triage replaces the title, that section SHALL also hold the reporter's title.

#### Scenario: A second triage
- **WHEN** an issue already in the format is triaged again
- **THEN** its Original issue section is kept as it was and the rest is rewritten

#### Scenario: A retitled issue
- **WHEN** triage replaces the title "it breaks" with a clearer one
- **THEN** the Original issue section holds "it breaks" as the reporter's title

#### Scenario: Retitled twice
- **WHEN** an issue whose Original issue section already holds a title is retitled again
- **THEN** the section still holds the first title only

### Requirement: What triage writes

Triage SHALL write to the issue only when its verdict is complete: the body, the title when the verdict carries a new one, the kind label, one stage label, and one comment. A verdict SHALL carry a new title only when the reporter's is unclear, misleading or too vague. The new title SHALL say in plain words what the issue is about and SHALL NOT guess a cause. A verdict without a title SHALL leave the title unchanged, and a title that is empty SHALL be rejected as an invalid report. `split` SHALL comment with the proposed sub-issues; `not planned` SHALL add `duplicate` or `wontfix` and leave the issue open.

#### Scenario: Interrupted
- **WHEN** a person presses Ctrl-C during triage
- **THEN** the issue on GitHub is unchanged, its title included

#### Scenario: A verdict with a title
- **WHEN** the verdict carries a new title
- **THEN** the issue's title is set to it along with the body

#### Scenario: A verdict without a title
- **WHEN** the verdict carries no title
- **THEN** the issue's title is unchanged

#### Scenario: An empty title
- **WHEN** the report carries a blank title
- **THEN** the report is rejected and nothing is written to the issue

### Requirement: A stale verdict

A verdict SHALL record its basis: the body after triage's rewrite and the comments of people. When either changes, the verdict SHALL be stale. A change of title SHALL NOT make it stale.

#### Scenario: The reporter edits the body
- **WHEN** the reporter edits #12's body after triage
- **THEN** `fx issues` marks #12's verdict as stale

#### Scenario: Triage retitles
- **WHEN** triage replaces #12's title
- **THEN** `fx issues` does not mark #12's verdict as stale
