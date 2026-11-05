## ADDED Requirements

### Requirement: The tab title names the project

The UI SHALL set the browser tab title to the project's repo name followed by " - fx", using the same `repo` value the project button shows. While the repo name is not known, the title SHALL be "fx".

#### Scenario: The project has loaded
- **WHEN** the UI has loaded the project `galpin/factory`
- **THEN** the tab title is "galpin/factory - fx"

#### Scenario: The project has not loaded
- **WHEN** the repo name is not yet known
- **THEN** the tab title is "fx"
