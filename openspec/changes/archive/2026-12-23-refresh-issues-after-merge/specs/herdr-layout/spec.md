## MODIFIED Requirements

### Requirement: The idle card lists the open issues

While the shown space has no agents, the idle card SHALL list the repository's open issues from `fx issues --json`, run through the `fx` path in `costs.json`, grouped by fx stage in fx's stage order with issues that have no stage last, each with its number, title and next step. The mod SHALL run it when the card is first drawn for a space, when the mod reads a `costs.json` for that space with a new `updated_at`, as it does within about 30 seconds of an `fx merge`, and otherwise about once a minute. It SHALL not run it while the space has agents. Clicking an issue SHALL open it on GitHub. Until a list arrives, or when there are no open issues, the card SHALL show the moon.

#### Scenario: A space with no agents
- **WHEN** the shown space has no agents and its repository has open issues
- **THEN** the idle card lists them under their stages with their next steps

#### Scenario: Clicking an issue
- **WHEN** the person clicks an issue in the list
- **THEN** the issue opens on GitHub

#### Scenario: An agent starts
- **WHEN** an agent starts in the space
- **THEN** the board replaces the idle card and the mod stops running `fx issues --json`

#### Scenario: An issue is merged
- **WHEN** an issue in the shown space's repository is merged with `fx merge` while the space has no agents
- **THEN** within about 30 seconds the idle card runs `fx issues --json` again and no longer lists the merged issue
