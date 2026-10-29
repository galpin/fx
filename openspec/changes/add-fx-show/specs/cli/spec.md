## ADDED Requirements

### Requirement: Show an issue

`fx show <issue>` SHALL print the issue as plain text: a header with its number, title, state (open or closed), author, created date, labels and URL; then its body; then every comment in order, each with its author and date. It SHALL fetch the issue through `gh`, work for open and closed issues, and NOT need a live change. It SHALL colour status only through the shared output helpers, respect `NO_COLOR`, and stay readable when piped. When the issue does not exist it SHALL say so and exit `1`.

#### Scenario: Show an issue with comments
- **WHEN** a person runs `fx show 12` and #12 has a body and two comments
- **THEN** fx prints the header, the body, then both comments in order with author and date, and exits `0`

#### Scenario: Show a closed issue
- **WHEN** a person runs `fx show 12` and #12 is closed
- **THEN** the header's state reads closed

#### Scenario: No such issue
- **WHEN** a person runs `fx show 999` and no issue #999 exists
- **THEN** fx prints that the issue does not exist and exits `1`

#### Scenario: Piped output
- **WHEN** the output is piped or `NO_COLOR` is set
- **THEN** it carries no colour codes
