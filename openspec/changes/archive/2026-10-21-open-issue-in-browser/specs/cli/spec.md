## ADDED Requirements

### Requirement: Open an issue in the browser

`fx open <issue>` SHALL open the issue on GitHub in the person's default browser by running `gh issue view <issue> --web` for the project's repository. It SHALL NOT need a live change, and SHALL exit `1` with `gh`'s message when `gh` fails.

#### Scenario: Open an issue
- **WHEN** a person runs `fx open 12`
- **THEN** fx runs `gh issue view 12 --web` for the project's repository, which opens issue #12 in the default browser

#### Scenario: gh fails
- **WHEN** `gh issue view` exits non-zero
- **THEN** fx prints `gh`'s error and exits `1`
