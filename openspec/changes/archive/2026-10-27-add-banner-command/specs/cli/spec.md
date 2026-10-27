## ADDED Requirements

### Requirement: Print an ASCII cat

`fx banner` SHALL print ASCII art of a cat on stdout and exit `0`. It SHALL take no arguments or flags, and the art SHALL be plain ASCII with no escape codes.

#### Scenario: Banner
- **WHEN** a person runs `fx banner`
- **THEN** fx prints an ASCII art cat on stdout and exits `0`

#### Scenario: Listed in help
- **WHEN** a person runs `fx --help`
- **THEN** the list of subcommands includes `banner` with a one-line description
