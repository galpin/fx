## ADDED Requirements

### Requirement: OpenSpec only where it's used

`fx check` SHALL list OpenSpec's skills and the `openspec` tool, and count them when missing, only in a repository with an `openspec` folder. Without one, it SHALL leave them out and say the repository doesn't use OpenSpec.

#### Scenario: No openspec folder
- **WHEN** the repository has no `openspec` folder, and neither OpenSpec's skills nor the `openspec` CLI are installed
- **THEN** `fx check` lists no OpenSpec skill or tool, says the repository doesn't use OpenSpec, and passes when everything else is there

#### Scenario: openspec folder without the CLI
- **WHEN** the repository has an `openspec` folder and the `openspec` CLI isn't on PATH
- **THEN** `fx check` says `openspec` is missing and fails
