## MODIFIED Requirements

### Requirement: The Explore workspace

The Explore workspace SHALL poll `GET /api/issues/{n}/explore` every second while `busy` and every five seconds otherwise. Its header SHALL show the issue link and title, "Exploring", "explorer · {model} · ${usd}", **File and triage N issues** (N the Next drafts), and Close. The button SHALL call `POST /api/issues/{n}/explore/file`, and SHALL be disabled while `busy` and when there is nothing to file: no drafts, no pending change and no edited Later line. Its tabs SHALL be Chat, Outline and Terminal; Terminal SHALL be the project shell and start the first time it shows. The Breakdown panel SHALL mark a pending edited sub-issue "edited" and strike through a pending removed one. A filed sub-issue that is not waiting SHALL show its state and no way to change it.

#### Scenario: Filing
- **WHEN** a person presses File and triage 3 issues
- **THEN** `POST /api/issues/{n}/explore/file` is called and the chat shows the working dot until `busy` ends

#### Scenario: Pending marks
- **WHEN** the state holds #147 as edited and #148 as removed
- **THEN** #147 reads "edited" and #148 is struck through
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
