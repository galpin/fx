## ADDED Requirements

### Requirement: The reader links the issue number to GitHub

The header line of the issue reader SHALL show `#<number>` as a link to the issue's `url`. The link SHALL open in a new tab without giving the new page access to the opener, and SHALL have the title `Open issue #<number>`. The rest of the header line SHALL be unchanged. The rows of the Issues list SHALL keep showing the number as plain text.

#### Scenario: Opening the issue on GitHub
- **WHEN** a person reads issue 7 whose `url` is `https://github.com/galpin/factory/issues/7`
- **THEN** `#7` in the header line is a link to that URL that opens in a new tab
