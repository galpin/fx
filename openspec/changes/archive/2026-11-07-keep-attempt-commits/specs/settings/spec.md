## MODIFIED Requirements

### Requirement: Known keys only

The keys SHALL be `setup`, `checks`, `verify`, `fxSkill`, `keepAttempts`, `roles`, `checkpoints`, `agents`, `tiers` and `limits`. An unknown key SHALL be an error naming its file.

#### Scenario: A typo
- **WHEN** a settings file holds the key `chekcs`
- **THEN** every command fails, naming the key and the file

## ADDED Requirements

### Requirement: Keeping attempts

`keepAttempts` SHALL be a boolean, `true` by default. When `true`, factory records and pins the commit of each propose, build and fix attempt; when `false` it does neither.

#### Scenario: Default
- **WHEN** no settings file sets `keepAttempts`
- **THEN** `fx settings` shows `true`, marked as factory's
