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

### Requirement: Agent environment

An entry under `agents` MAY hold `env`, an object of string names to string values, in any settings file. Each time factory starts that agent, the process SHALL run with those variables set on top of factory's own environment. Values SHALL be used literally, with no expansion. An agent without `env` SHALL start as before. Across files, `env` SHALL merge per variable name.

#### Scenario: A variable reaches the agent
- **WHEN** `agents.opencode.env` sets `OLLAMA_HOST` to `http://box:11434`
- **THEN** the opencode process starts with `OLLAMA_HOST` set to that value

#### Scenario: Layers merge per variable
- **WHEN** the repository file sets `A` and `B` in an agent's `env` and the user file sets `B`
- **THEN** the effective `env` holds the repository's `A` and the user file's `B`

#### Scenario: A value that is not a string
- **WHEN** an agent's `env` holds a number
- **THEN** every command fails, naming the file

### Requirement: The renamed shaper role is refused

A `roles` key `shaper` SHALL be an error naming `proposer`, never ignored.

#### Scenario: An old settings file
- **WHEN** a settings file holds `"roles": { "shaper": {} }`
- **THEN** every command fails, and the error names `proposer`
