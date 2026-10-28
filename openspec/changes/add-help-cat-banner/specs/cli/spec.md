## ADDED Requirements

### Requirement: Help opens with a cat banner

`fx --help` and `fx -h` SHALL print an ASCII-art cat, as plain text with no colour and no line wider than 80 columns, before the usage text. The rest of the help text SHALL be unchanged. Subcommand help and all other output SHALL NOT show the banner.

#### Scenario: Top-level help
- **WHEN** a person runs `fx --help` or `fx -h`
- **THEN** fx prints the cat banner first, then the usage text listing every subcommand and option

#### Scenario: Subcommand help
- **WHEN** a person runs `fx issues --help`
- **THEN** fx prints no banner
