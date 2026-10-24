## ADDED Requirements

### Requirement: Creating an issue

`POST /api/issues` SHALL create an issue on the project's repository through `gh issue create` with `title` as its title and `body` as its description, and SHALL answer with the new issue's number. It SHALL refuse a blank title and SHALL accept a blank or missing description.

#### Scenario: A title and description
- **WHEN** the page posts `{ "title": "Reminders send twice", "body": "Seen on prod." }` to `/api/issues`
- **THEN** GitHub has a new open issue with that title and description, and the route answers with its number

#### Scenario: A title alone
- **WHEN** the page posts `{ "title": "Reminders send twice" }` to `/api/issues`
- **THEN** the issue is created with an empty description

#### Scenario: A blank title
- **WHEN** the page posts `{ "title": "  " }` to `/api/issues`
- **THEN** the route answers with an error and no issue is created

### Requirement: The Issues view creates an issue

The Backlog header SHALL show a New issue control. Using it SHALL open a composer in place of the reader with a title field, a Markdown description field, and Create and Cancel actions. Create SHALL be unavailable while the title is blank. Cmd or Ctrl Enter SHALL create, and Esc or Cancel SHALL close the composer. Creating SHALL post to the create route and the page SHALL refetch the issues, so the new issue shows in the backlog. When the write fails the composer SHALL stay open, show the error and keep the title and description as typed.

#### Scenario: Create an issue
- **WHEN** the person presses New issue, enters a title and description and presses Create
- **THEN** the issue is created on GitHub, the composer closes and the issue shows in the backlog after the refetch

#### Scenario: Creation fails
- **WHEN** the person presses Create and GitHub refuses
- **THEN** the page shows the error and the composer keeps the title and description as typed

#### Scenario: Cancel
- **WHEN** the person presses Esc in the composer
- **THEN** the composer closes and nothing is created
