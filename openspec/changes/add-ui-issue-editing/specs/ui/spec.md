## ADDED Requirements

### Requirement: Editing an issue

`POST /api/issues/:n` SHALL set the issue's title from `title` and its body from `body`, each when it is given and not blank, through `gh issue edit`. `POST /api/issues/:n/comments` SHALL add `body` as a comment through `gh issue comment`, and SHALL refuse a blank one.

#### Scenario: A new title
- **WHEN** the page posts `{ "title": "Reminders send twice" }` to `/api/issues/12`
- **THEN** #12's title on GitHub is `Reminders send twice`

#### Scenario: A comment
- **WHEN** the page posts `{ "body": "Seen on prod too." }` to `/api/issues/12/comments`
- **THEN** #12 has that comment on GitHub

### Requirement: The reader edits in place

The reader SHALL show the description as the first card of the thread, above the comments, with the same author and age header. The person SHALL be able to edit the title in place and the description as Markdown inside its card. Enter saves the title, Cmd or Ctrl Enter saves the description, and Esc cancels. Cancel and Save sit below the description. The reader SHALL offer a composer that posts a comment. After each write the page SHALL refetch the issues.

#### Scenario: Edit the title
- **WHEN** the person clicks the title, changes it and presses Enter
- **THEN** the new title is written to GitHub and shows in the backlog and the reader

#### Scenario: Edit the description
- **WHEN** the person edits the description
- **THEN** the card stays first in the thread with its header, a Markdown textarea shows in place of the rendered description, and Cancel and Save show at the bottom of the card
