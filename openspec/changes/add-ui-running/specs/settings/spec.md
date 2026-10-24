## MODIFIED Requirements

### Requirement: Known keys only

The keys SHALL be `setup`, `checks`, `verify`, `roles`, `checkpoints`, `agents`, `tiers` and `limit`. An unknown key SHALL be an error naming its file.

#### Scenario: A typo
- **WHEN** a settings file holds the key `chekcs`
- **THEN** every command fails, naming the key and the file

### Requirement: Defaults

Without any file, `checks` SHALL be empty, `checkpoints` SHALL be `none`, `limit` SHALL be `2`, `agents` SHALL hold `claude` running the Claude Code ACP adapter, and `tiers` SHALL be `claude/haiku`, `claude/sonnet` and `claude/opus`.

#### Scenario: No settings
- **WHEN** no settings file exists
- **THEN** `fx settings` shows the defaults, each marked as factory's

## ADDED Requirements

### Requirement: The limit

`limit` SHALL be a whole number of at least 1: how many changes `fx ui` drives at once. It belongs with `agents` and `tiers` in the person's own settings.

#### Scenario: Set in the user file
- **WHEN** `~/.factory/settings.jsonc` sets `limit` to `3`
- **THEN** `fx settings` shows `limit 3` from that file
