## MODIFIED Requirements

### Requirement: Parents in the Issues view

The backlog SHALL stay a flat list. A sub-issue of a listed parent SHALL show "part of #N" in muted text on its row, and a parent row SHALL show `merged/total`. The reader of a parent SHALL show a `parent` chip beside the kind chip, a bar with one segment per sub-issue and Later line, the status line with "$N.NN so far", the outline's Outcome and Decided as cards, the sub-issues with their stage, and the Later lines. Its one action SHALL be Explore, which starts the explorer session and opens the Explore workspace. Running and Queue rows of a sub-issue SHALL show "part of #N" in muted text. Nothing about a parent SHALL appear under Needs you, and the floor SHALL be unchanged.

#### Scenario: Flat backlog
- **WHEN** #144 is a sub-issue of listed parent #140
- **THEN** #144 and #140 are both top-level rows, #144 reads "part of #140", and #140 shows `1/5`

#### Scenario: Running row
- **WHEN** #142, a sub-issue of #140, is running
- **THEN** its Running row reads "part of #140"

#### Scenario: Explore enabled
- **WHEN** a person presses Explore on parent #140
- **THEN** `POST /api/issues/140/explore` is called and the Explore workspace opens

## ADDED Requirements

### Requirement: The Explore workspace

The Explore workspace SHALL poll `GET /api/issues/{n}/explore` every second while `busy` and every five seconds otherwise. Its header SHALL show the issue link and title, "Exploring", "explorer · {model} · ${usd}", **File and triage N issues** (N the Next drafts), disabled, and Close. Its tabs SHALL be Chat, Outline and Terminal; Terminal SHALL be the project shell and start the first time it shows.

The Chat tab SHALL show the person's messages on the right and the explorer's on the left as Markdown. Under each explorer message it SHALL show its actions: `+ title` for added, `− title` struck through for removed, `↓ title, now second` for moved and `✎ title` for edited, with a removed, moved or edited draft's title taken from the earlier action that named its id, and its refusals in muted text. While `busy` it SHALL show a working dot and the `activity`. The reply box SHALL send on Enter or Send and be disabled while `busy`.

Beside the chat, a Breakdown panel SHALL read "Breakdown · N drafts" and list filed sub-issues (read-only, with their state) then the numbered Next drafts with their notes, the last-changed draft marked with a selection bar, then the Later lines with dashed marks. The Outline tab SHALL show the outcome and the decided lines.

Close SHALL call `DELETE /api/issues/{n}/explore`. With Next drafts it SHALL first ask "Close the chat? N drafts aren't filed and will be lost.".

#### Scenario: Actions apply
- **WHEN** the explorer replies adding two drafts, then the person asks to drop one and the explorer replies removing it
- **THEN** the second message shows `− title` struck through with the title it was added under, and the Breakdown lists one draft

#### Scenario: Busy
- **WHEN** the state is `busy` with activity "Reading drive.rs"
- **THEN** the chat shows the working dot and "Reading drive.rs", the reply box is disabled, and the state is polled every second

#### Scenario: Refusal
- **WHEN** an explorer message has a refused reason
- **THEN** it shows in muted text under that message

#### Scenario: Closing with drafts
- **WHEN** three drafts are unfiled and the person presses Close
- **THEN** the dialog asks "Close the chat? 3 drafts aren't filed and will be lost." and `DELETE` is called only once they confirm

#### Scenario: Closing with none
- **WHEN** no draft is unfiled and the person presses Close
- **THEN** `DELETE` is called and the workspace closes
