## MODIFIED Requirements

### Requirement: Add files and triages an idea

`fx add <idea>...` SHALL file each idea as a GitHub issue and then triage it as `fx triage <n>` does, printing the issue number, the verdict and the issue's URL. The title SHALL be the idea's first line, cut at a word boundary under 72 characters. The body SHALL be the rest of the idea, and empty for a one-line idea. Ideas SHALL be added in turn. When one fails, `fx add` SHALL report it, carry on with the rest and exit `1`. It SHALL NOT ask `Start it now?`. When triage fails, the issue SHALL stay filed and `fx issues` SHALL show it as `not triaged`.

When `fx add` is given exactly one idea, has a terminal, and triage ends in needs info, it SHALL ask each of the triager's questions as `fx triage <n>` does, post the answers as one comment, triage the issue again and print the new verdict. It SHALL repeat while the verdict is needs info. When the person chooses later, it SHALL post nothing and leave the issue filed and needs info. With several ideas, or without a terminal, it SHALL ask nothing.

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

#### Scenario: One idea needs info
- **WHEN** a person runs `fx add` with one idea in a terminal and triage ends in needs info
- **THEN** fx asks each question, posts the answers as one comment, triages again and prints the new verdict

#### Scenario: Later
- **WHEN** the person chooses later at a question
- **THEN** nothing is posted and the issue stays filed and needs info

#### Scenario: Several ideas or no terminal
- **WHEN** a person runs `fx add "a" "b"`, or runs `fx add` with one idea without a terminal, and triage ends in needs info
- **THEN** fx asks no questions
