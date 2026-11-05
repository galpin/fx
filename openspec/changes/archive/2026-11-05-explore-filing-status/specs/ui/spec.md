## MODIFIED Requirements

### Requirement: The Explore workspace

The Explore workspace SHALL poll `GET /api/issues/{n}/explore` every second while `busy` and every five seconds otherwise. Its header SHALL show the issue link and title, "Exploring", "explorer · {model} · ${usd}", and Close. **File and triage N issues** (N the Next drafts) SHALL sit at the foot of the Breakdown panel, not in the header; it SHALL call `POST /api/issues/{n}/explore/file`, and SHALL be disabled while `busy`. Its tabs SHALL be Chat, Outline and Terminal; Terminal SHALL be the project shell and start the first time it shows. The Breakdown panel SHALL mark a pending edited sub-issue "edited" and strike through a pending removed one. A filed sub-issue that is not waiting SHALL show its state and no way to change it. When a filing ends, the Chat tab SHALL show a status line and the workspace SHALL stay open. After issues were filed it SHALL read "Filed N issues" with a link to each, and say the chat can carry on or be closed. If the filing stopped, or the file request failed, it SHALL show the reason, from the "Filing stopped" line or the request's error. A new filing, or Close, SHALL clear it.

#### Scenario: Filing
- **WHEN** a person presses File and triage 3 issues
- **THEN** `POST /api/issues/{n}/explore/file` is called and the chat shows the working dot until `busy` ends

#### Scenario: File and triage is in the Breakdown
- **WHEN** the Explore workspace shows the Chat tab
- **THEN** File and triage is at the foot of the Breakdown panel and the header holds no button but Close

#### Scenario: Filing finished
- **WHEN** a filing ends and three issues are newly in `filed`
- **THEN** the Chat tab shows "Filed 3 issues" with a link to each, says the chat can carry on or be closed, and the workspace stays open

#### Scenario: Filing stopped
- **WHEN** a filing ends with a new "Filing stopped: …" message
- **THEN** the Chat tab shows that reason as an alert and no "Filed" message

#### Scenario: File request refused
- **WHEN** `POST /api/issues/{n}/explore/file` fails
- **THEN** the Chat tab shows the error as an alert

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
