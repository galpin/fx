## ADDED Requirements

### Requirement: The header links to the repository

The header SHALL show the repo name as a link to the repository's page. For a repo named `owner/name` the link SHALL go to `https://github.com/owner/name`. For a repo named `host/owner/name` it SHALL go to `https://host/owner/name`. The link SHALL open in a new tab without giving the new page access to the opener, SHALL be reachable by keyboard with a visible focus style, and SHALL have an accessible name that contains the repo name and says it opens GitHub. When the repo name is empty or does not have two or three segments, the header SHALL show it as plain text.

#### Scenario: A github.com repo
- **WHEN** the repo is `galpin/factory`
- **THEN** the header link goes to `https://github.com/galpin/factory`, opens in a new tab, and has the accessible name `Open galpin/factory on GitHub`

#### Scenario: A repo on another host
- **WHEN** the repo is `git.example.com/acme/widgets`
- **THEN** the header link goes to `https://git.example.com/acme/widgets`

#### Scenario: Every view
- **WHEN** the person switches between Issues and Agents
- **THEN** the same link is in the header

#### Scenario: No usable repo name
- **WHEN** the repo name is empty
- **THEN** the header shows no link
