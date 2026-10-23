## ADDED Requirements

### Requirement: The renamed shaper role is refused

A `roles` key `shaper` SHALL be an error naming `proposer`, never ignored.

#### Scenario: An old settings file
- **WHEN** a settings file holds `"roles": { "shaper": {} }`
- **THEN** every command fails, and the error names `proposer`
