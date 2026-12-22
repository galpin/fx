## ADDED Requirements

### Requirement: The idle card lists the open issues

While the shown space has no agents, the idle card SHALL list the repository's open issues from `fx issues --json`, run through the `fx` path in `costs.json`, grouped by fx stage in fx's stage order with issues that have no stage last, each with its number, title and next step. The mod SHALL run it when the card is first drawn for a space and then about once a minute, and SHALL not run it while the space has agents. Clicking an issue SHALL open it on GitHub. Until a list arrives, or when there are no open issues, the card SHALL show the moon.

#### Scenario: A space with no agents
- **WHEN** the shown space has no agents and its repository has open issues
- **THEN** the idle card lists them under their stages with their next steps

#### Scenario: Clicking an issue
- **WHEN** the person clicks an issue in the list
- **THEN** the issue opens on GitHub

#### Scenario: An agent starts
- **WHEN** an agent starts in the space
- **THEN** the board replaces the idle card and the mod stops running `fx issues --json`
