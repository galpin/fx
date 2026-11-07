## MODIFIED Requirements

### Requirement: Known keys only

The keys SHALL be `setup`, `checks`, `verify`, `fxSkill`, `roles`, `checkpoints`, `agents`, `tiers` and `limits`. An unknown key SHALL be an error naming its file.

#### Scenario: A typo
- **WHEN** a settings file holds the key `chekcs`
- **THEN** every command fails, naming the key and the file
