## MODIFIED Requirements

### Requirement: Parents in the Issues view

The backlog SHALL stay a flat list. A sub-issue of a listed parent SHALL show "part of #N" in muted text on its row, and a parent row SHALL show `merged/total`. The reader of a parent SHALL show a `parent` chip beside the kind chip, a bar with one segment per sub-issue and Later line, the status line with "$N.NN so far", the outline's Outcome and Decided as cards, the sub-issues with their stage, and the Later lines. Each sub-issue row that is in the backlog SHALL be a keyboard-focusable link that selects that sub-issue in the Issues view; a sub-issue not in the backlog, and every Later line, SHALL stay plain text. Its one action SHALL be Explore, which starts the explorer session and opens the Explore workspace. Running and Queue rows of a sub-issue SHALL show "part of #N" in muted text. Nothing about a parent SHALL appear under Needs you, and the floor SHALL be unchanged.

#### Scenario: Flat backlog
- **WHEN** #144 is a sub-issue of listed parent #140
- **THEN** #144 and #140 are both top-level rows, #144 reads "part of #140", and #140 shows `1/5`

#### Scenario: Running row
- **WHEN** #142, a sub-issue of #140, is running
- **THEN** its Running row reads "part of #140"

#### Scenario: Explore enabled
- **WHEN** a person presses Explore on parent #140
- **THEN** `POST /api/issues/140/explore` is called and the Explore workspace opens

#### Scenario: Open a sub-issue
- **WHEN** a person activates the row of listed sub-issue #144 in the Sub-issues card of #140
- **THEN** #144 is selected and its reader opens in the Issues view

#### Scenario: Sub-issue not in the backlog
- **WHEN** sub-issue #141 of #140 is merged and not in the backlog
- **THEN** its row in the Sub-issues card is plain text, not a link
