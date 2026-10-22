## ADDED Requirements

### Requirement: Serve the web UI

`fx ui` SHALL start the local web UI server, as the `ui` capability specifies, and SHALL be listed in `fx --help`. It SHALL run inside a repository like every other command.

#### Scenario: Listed in help
- **WHEN** a person runs `fx --help`
- **THEN** the list of subcommands includes `ui`
