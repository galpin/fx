## ADDED Requirements

### Requirement: Add files and triages an idea

`fx add <idea>...` SHALL file each idea as a GitHub issue and then triage it as `fx triage <n>` does, printing the issue number, the verdict and the issue's URL. The title SHALL be the idea's first line, cut at a word boundary under 72 characters. The body SHALL be the rest of the idea, and empty for a one-line idea. Ideas SHALL be added in turn. When one fails, `fx add` SHALL report it, carry on with the rest and exit `1`. It SHALL NOT ask `Start it now?`. When triage fails, the issue SHALL stay filed and `fx issues` SHALL show it as `not triaged`.

#### Scenario: One idea
- **WHEN** a person runs `fx add "copy branch name button in the workspace header"`
- **THEN** an issue with that title and an empty body is filed, it is triaged, and fx prints its number, the verdict and its URL without asking `Start it now?`

#### Scenario: A multi-line idea
- **WHEN** a person runs `fx add` with an idea of two lines
- **THEN** the title is the first line and the body is the second

#### Scenario: A long first line
- **WHEN** the idea's first line is longer than 72 characters
- **THEN** the title is cut at a word boundary under 72 characters and the rest of the line starts the body

#### Scenario: One fails
- **WHEN** a person runs `fx add "a" "b"` and triage of "a" fails
- **THEN** fx reports the failure, still files and triages "b", exits `1`, and "a" stays filed and shows as `not triaged` in `fx issues`
