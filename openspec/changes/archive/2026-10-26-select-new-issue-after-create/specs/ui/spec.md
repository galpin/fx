## MODIFIED Requirements

### Requirement: The Issues view creates an issue

The Backlog header SHALL show a New issue control. Using it SHALL open a composer in place of the reader with a title field, a Markdown description field, and Create and Cancel actions. Create SHALL be unavailable while the title is blank. Cmd or Ctrl Enter SHALL create, and Esc or Cancel SHALL close the composer. Creating SHALL post to the create route and the page SHALL refetch the issues, then select the new issue so it is highlighted in the backlog and shown in the reader. When the write fails the composer SHALL stay open, show the error and keep the title and description as typed.

#### Scenario: Create an issue
- **WHEN** the person presses New issue, enters a title and description and presses Create
- **THEN** the issue is created on GitHub, the composer closes, and after the refetch the new issue is selected in the backlog and shown in the reader

#### Scenario: Creation fails
- **WHEN** the person presses Create and GitHub refuses
- **THEN** the page shows the error and the composer keeps the title and description as typed, and the selection does not change

#### Scenario: Cancel
- **WHEN** the person presses Esc in the composer
- **THEN** the composer closes, nothing is created and the selection does not change
