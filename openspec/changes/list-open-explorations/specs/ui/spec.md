## ADDED Requirements

### Requirement: Exploring section

The right-hand panel of the Issues view SHALL show an Exploring section under Running and the queue in the Issues view only, not in the Agents view. It SHALL read "Nothing exploring." when `GET /api/explore` lists no session, and otherwise have a row per session with the issue number when there is one, the title or "New exploration" when empty, the count of unfiled drafts when above zero, a working mark while `busy`, and the cost. The page SHALL load the list on mount and after a session is begun, hidden, closed or gets its parent, so a browser refresh lists the open sessions again. Choosing a row SHALL open that session's Explore dialog, on `/api/issues/{n}/explore` when it has a number and `/api/explore/{key}` otherwise. Rows and labels SHALL follow `docs/design`.

#### Scenario: Rows after a refresh
- **WHEN** two sessions are open and the page is reloaded
- **THEN** the Exploring section shows a row for each

#### Scenario: Opening a row
- **WHEN** a person chooses the row for #30
- **THEN** the Explore dialog opens on that session with its conversation and drafts

#### Scenario: None open
- **WHEN** no session is open
- **THEN** the Exploring section reads "Nothing exploring."

### Requirement: Hiding the Explore dialog

The Explore dialog SHALL have a Hide control beside Close in its header. Hide, Esc and a click on the scrim SHALL close the dialog without calling `DELETE`, without asking, and leave the session open and listed in the Exploring section. Close SHALL stay the discard: it SHALL call `DELETE` and keep its confirmations, "Close the chat? N drafts aren't filed and will be lost." and "Discard this exploration?". This replaces the workspace's Close-only exit.

#### Scenario: Hide with unfiled drafts
- **WHEN** three drafts are unfiled and the person presses Hide, Esc or the scrim
- **THEN** the dialog closes, nothing is asked, `DELETE` is not called and the session has a row in Exploring

#### Scenario: Close still discards
- **WHEN** the person presses Close with no draft unfiled and no message sent
- **THEN** `DELETE` is called, the dialog closes and the row is gone
