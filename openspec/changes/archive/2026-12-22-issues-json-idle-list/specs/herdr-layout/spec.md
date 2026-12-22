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

### Requirement: The idle card asks Mission Control to triage or start an issue

When an issue's next step names `fx:triage <n>` or `fx:go <n>` and the space's first tab runs an agent, its row SHALL have a Triage or Go button. The button SHALL send that skill to the agent, as `/fx:go <n>` to Claude Code, `$fx:go <n>` to Codex and `fx:go <n>` to any other agent, and move the keyboard to it. A row SHALL have no button when the first tab runs no agent.

#### Scenario: Starting an issue
- **WHEN** Claude Code runs in Mission Control and the person clicks Go on an issue whose next step is `fx:go 318`
- **THEN** Mission Control receives `/fx:go 318` and gets the keyboard

#### Scenario: No agent in Mission Control
- **WHEN** the space's first tab runs a shell
- **THEN** no row has a Triage or Go button
