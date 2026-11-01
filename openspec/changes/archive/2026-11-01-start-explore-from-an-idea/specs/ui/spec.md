## ADDED Requirements

### Requirement: Exploring from an idea in the UI

The Issues view SHALL have an **Explore** button beside New issue, and the add bar SHALL show a row "Explore '{text}'" whenever text is typed; either SHALL call `POST /api/explore` (with the typed text as `idea` for the row) and open the Explore workspace on the session it returns, polling `GET /api/explore/{key}`. Until the state holds a `number`, the header SHALL show the state's `title`, or "New exploration" when it is empty, in place of the issue link and title, and File and triage SHALL call `POST /api/explore/{key}/file`. Once the state holds a `number`, the workspace SHALL switch to the `/api/issues/{n}/explore` routes, show the issue link and title as for any parent, and the Issues list SHALL reload. Closing a session with no parent and at least one sent message SHALL ask "Discard this exploration?" before `DELETE` is called; with none it SHALL close at once.

#### Scenario: The button
- **WHEN** a person presses Explore beside New issue
- **THEN** `POST /api/explore` is called and the workspace opens with the header "New exploration"

#### Scenario: The add bar row
- **WHEN** a person types "offline mode" in the add bar and chooses "Explore 'offline mode'"
- **THEN** `POST /api/explore` is called with that idea, the bar closes, and the workspace opens

#### Scenario: A proposed title
- **WHEN** the state's title becomes "Work offline"
- **THEN** the header shows "Work offline"

#### Scenario: The parent appears
- **WHEN** the state gains `number` 170
- **THEN** the header shows `#170` and the title, File and triage and the polling use `/api/issues/170/explore`, and the Issues list reloads

#### Scenario: Discarding
- **WHEN** a person who has sent a message presses Close before anything is filed
- **THEN** the dialog asks "Discard this exploration?" and `DELETE /api/explore/{key}` is called only once they confirm

#### Scenario: Closing an empty chat
- **WHEN** a person presses Close before sending a message
- **THEN** `DELETE` is called and the workspace closes
