## ADDED Requirements

### Requirement: Deciding at a stop

`POST /api/runs/:n/decide` SHALL take `{ "action": "<name>" }` plus the action's text field and act as the matching prompt answer in the CLI would. `approve` records the approval and assigns the issue. `revise` with `notes` records the revision and, at the merge stop, turns the ready pull request back into a draft. `drop` discards the change, its worktree and its labels. `go_on` with `notes` records going on past the checkpoint. `answer` with `answer` records the answer to the lead's question. `message` with `message` records a new Conventional Commit message. `merge` lands the change as `fx merge` does. After recording, the server SHALL drive the change on. The server SHALL refuse an action the change's current stop does not allow, with a message naming the stop.

#### Scenario: Approve
- **WHEN** #12 waits at `Approve?` and the page posts `{ "action": "approve" }`
- **THEN** the log records a manual approval, the server assigns the issue to the person, and the server builds #12

#### Scenario: Wrong stop
- **WHEN** #12 waits at `Approve?` and the page posts `{ "action": "merge" }`
- **THEN** the response is an error saying #12 waits for approval, and nothing is recorded

### Requirement: The agent panel

Selecting a change on the Agents view SHALL open a panel with the issue link, the title, the status, the stage bar, the latest message and the actions of the change's stop. Those are Approve, Revise and Drop at a proposal; Go on and Revise at a checkpoint; the question's options, the recommended one marked, and a free answer at a question; Merge, Edit message and Revise when ready to merge. Revise and the free answer SHALL take text inline. The panel SHALL close with its button, `Esc`, or a click on empty floor.

#### Scenario: A question
- **WHEN** #12 waits at the lead's question with two options
- **THEN** the panel shows the question, two option buttons with the recommended one marked, and a field for an answer in the person's own words

### Requirement: The workspace

`E` or the panel's button SHALL morph the panel into a workspace that fills the floor, with a header and the tabs Spec, Changes and Terminal. The header SHALL carry the issue link, title and status at its start, and at its end the stop's main action, when there is one, then back to panel and close. On a narrow floor the header SHALL wrap rather than clip. The dismiss SHALL be the morph reversed. Under reduced motion the workspace SHALL appear and disappear at once.

#### Scenario: Open and close
- **WHEN** the panel is open and the person presses `E`, then `Esc`
- **THEN** the workspace opens, then closes back to the panel

#### Scenario: Close from the workspace
- **WHEN** the person closes the workspace with its close button
- **THEN** the Agents view shows the floor again, in view and with nothing selected
