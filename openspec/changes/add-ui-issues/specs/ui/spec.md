## ADDED Requirements

### Requirement: The issues route

`GET /api/issues` SHALL return the repository's open issues, read from GitHub on every call, each with its number, title, URL, body, author, creation time, comments (author, body, time), labels, kind, stage, standing (`needs_you`, `in_flight`, `queued` or `rest`), whether it has a live change and whether a process is driving that change. The list SHALL be ordered as `fx issues` orders it.

#### Scenario: Read the issues
- **WHEN** the page requests `/api/issues` and #18 is `proposed` with `fx: needs you`, #15 is `building` and #21 is `queued`
- **THEN** the response lists #18, then #15, then #21, with their standings

### Requirement: Queue and unqueue

`POST /api/issues/:n/queue` SHALL label the issue `fx: queued`. `DELETE /api/issues/:n/queue` SHALL remove the issue's stage label, and SHALL refuse with a message when the issue has a live change, since that is a drop.

#### Scenario: Queue
- **WHEN** the page posts to `/api/issues/21/queue`
- **THEN** #21 carries `fx: queued` on GitHub

#### Scenario: Unqueue a running issue
- **WHEN** the page deletes `/api/issues/12/queue` and #12 has a live change
- **THEN** the response is an error naming `fx drop 12`, and the labels are unchanged

### Requirement: The Issues view

The Issues view SHALL show the backlog (open issues not queued and without a live change) with number, title, labels, author, age and comment count; the selected issue's title, labels, Markdown body and comments, with the Markdown sanitised; and the Queue list in order. The reader SHALL offer Queue for a backlog issue, Remove from queue for a queued one, Running and Open in Agents for one with a live change, and Merged for a merged one. While the backlog sits beside the reader, it SHALL stay in view and scroll on its own. `J` and `K` SHALL move the selection, `Q` SHALL queue it. The page SHALL refetch issues after each write it makes, when the window regains focus, and once a minute.

#### Scenario: Queue from the keyboard
- **WHEN** #21 is selected and the person presses `Q`
- **THEN** #21 leaves the backlog and appears in the Queue list

#### Scenario: A long backlog
- **WHEN** the backlog sits beside the reader, is longer than the window, and the person scrolls it
- **THEN** only the backlog moves, and scrolling past its end does not scroll the reader; scrolling the reader leaves the backlog where it is

#### Scenario: Untrusted body
- **WHEN** an issue's body holds a script tag
- **THEN** the reader shows the body without running it
