# parent Specification

## Purpose
TBD - created by archiving change add-parent-concept. Update Purpose after archive.

## Requirements

### Requirement: The parent label

fx SHALL have a stage label `fx: parent` (colour `5319e7`) that replaces any other `fx:` stage label when set and wins over them when an issue carries several. `fx init` SHALL create it. fx SHALL NOT put `fx: needs you` on a parent.

#### Scenario: Init
- **WHEN** `fx init` runs
- **THEN** `fx: parent` exists in the repository

#### Scenario: Parent and queued
- **WHEN** an issue carries `fx: parent` and `fx: queued`
- **THEN** its phase is parent

### Requirement: Sub-issues

fx SHALL read a parent's sub-issues from GitHub in GitHub's order, open and closed, and SHALL add a sub-issue by the child's numeric id.

#### Scenario: Adding
- **WHEN** #150 adds #146 under #145
- **THEN** fx posts the numeric id of #146, not its number

### Requirement: The parent body

A parent's body SHALL start with `<!-- fx:issue v1 explore -->` and hold Outcome, Decided and Later sections and the Original issue section kept as triage keeps it. Sub-issues SHALL NOT be listed in it. Parsing then rendering an outline SHALL give the same outline.

#### Scenario: Round trip
- **WHEN** a body with a Later line `Name the parent on running rows` and an Original issue section is parsed and rendered
- **THEN** the output holds the same outcome, decisions, Later lines and Original issue section

### Requirement: The status

A parent's status SHALL be worked out from its sub-issues and Later lines and never stored. A sub-issue is merged when closed and merged or labelled `fx: merged`, running when it has a live change, queued when labelled `fx: queued`, and waiting otherwise while open. The status SHALL read `Exploring` while the chat is open and nothing is filed, `3 issues · 1 merged · 1 running · 1 queued · 2 later` with zero counts left out, and `All merged · close it` when every sub-issue has merged and no Later line is left.

#### Scenario: Counts
- **WHEN** three sub-issues are merged, running and queued and two Later lines remain
- **THEN** the status reads `3 issues · 1 merged · 1 running · 1 queued · 2 later`

#### Scenario: All merged
- **WHEN** every sub-issue has merged and there are no Later lines
- **THEN** the status reads `All merged · close it`

### Requirement: Guards

Triage, the queue, `fx go`, `fx ui` and the proposer SHALL each refuse or skip a parent, with a message naming what to do instead. The proposer SHALL also refuse any issue with open sub-issues, whatever its labels.

#### Scenario: Triage
- **WHEN** triage runs on a parent
- **THEN** it stops before the bot runs with "#N is a parent; explore it instead"

#### Scenario: Queue
- **WHEN** the person queues a parent
- **THEN** the request fails and the label is unchanged

#### Scenario: Go
- **WHEN** `fx go 145` runs on a parent with open sub-issues 146 and 147
- **THEN** it fails naming `fx go 146 147`

#### Scenario: UI
- **WHEN** a parent is also labelled queued
- **THEN** `fx ui` does not drive it

#### Scenario: Proposer
- **WHEN** an issue without the label has an open sub-issue and reaches the propose stage
- **THEN** no proposer runs and the message names the sub-issues
