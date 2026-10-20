# settings Specification

## Purpose
TBD - created by archiving change add-foundation. Update Purpose after archive.

## Requirements

### Requirement: Layered settings files

Settings SHALL come from factory's defaults, then `.factory/settings.jsonc` in the repository, then `~/.factory/settings.jsonc`, then `~/.factory/<owner>__<name>/settings.jsonc`, each over the one before. Objects SHALL merge key by key; any other value SHALL replace what is beneath it. Files SHALL be JSONC: comments and trailing commas allowed, nothing looser.

#### Scenario: A user file overrides the repository
- **WHEN** the repository sets `checkpoints` to `after build` and the user file sets it to `none`
- **THEN** the effective value is `none`

### Requirement: Known keys only

The keys SHALL be `setup`, `checks`, `verify`, `roles`, `checkpoints`, `agents` and `tiers`. An unknown key SHALL be an error naming its file.

#### Scenario: A typo
- **WHEN** a settings file holds the key `chekcs`
- **THEN** every command fails, naming the key and the file

### Requirement: Defaults

Without any file, `checks` SHALL be empty, `checkpoints` SHALL be `none`, `agents` SHALL hold `claude` running the Claude Code ACP adapter, and `tiers` SHALL be `claude/haiku`, `claude/sonnet` and `claude/opus`.

#### Scenario: No settings
- **WHEN** no settings file exists
- **THEN** `fx settings` shows the defaults, each marked as factory's

### Requirement: fx settings

`fx settings` SHALL print every key, its value and the file it comes from, and SHALL flag a repository key that a personal file overrides. It SHALL write nothing.

#### Scenario: An overridden key
- **WHEN** the user file overrides the repository's `checkpoints`
- **THEN** `fx settings` marks `checkpoints` as overriding the repository
