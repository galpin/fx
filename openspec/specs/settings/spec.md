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

The keys SHALL be `setup`, `checks`, `verify`, `fxSkill`, `keepAttempts`, `roles`, `checkpoints`, `agents`, `tiers` and `limits`. An unknown key SHALL be an error naming its file.

#### Scenario: A typo
- **WHEN** a settings file holds the key `chekcs`
- **THEN** every command fails, naming the key and the file

### Requirement: Defaults

Without any file, `checks` SHALL be empty, `checkpoints` SHALL be `none`, `agents` SHALL hold `claude` running the Claude Code ACP adapter, `tiers` SHALL be `claude/haiku`, `claude/sonnet` and `claude/opus`, `roles.<role>.tier` and `roles.<role>.skills` SHALL be those of the role's file in `roles/` (no `tier` for the builder), and `limits` SHALL be `fixes` 2 and `lead_steps` 6.

#### Scenario: No settings
- **WHEN** no settings file exists
- **THEN** `fx settings` shows the defaults, each marked as factory's

### Requirement: fx settings

`fx settings` SHALL print every key, its value and the file it comes from, and SHALL flag a repository key that a personal file overrides. For `roles` and `limits` it SHALL go one level deeper: each role's `tier` and `skills` and each limit, with its own file. It SHALL write nothing.

#### Scenario: An overridden key
- **WHEN** the user file overrides the repository's `checkpoints`
- **THEN** `fx settings` marks `checkpoints` as overriding the repository

#### Scenario: A role's skills from a project file
- **WHEN** the project file sets `roles.builder.skills` and nothing sets `roles.builder.tier`
- **THEN** `fx settings` shows the builder's skills from the project file and its other values as factory's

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

### Requirement: Role skills and tier are replaced

`roles.<role>.skills` in a file SHALL replace the role's skills beneath it, as any array does. `roles.<role>.tier` SHALL replace the role's tier. `roles.builder.tier` SHALL be an error saying the proposer picks the builder's tier.

#### Scenario: A project drops a bundled skill
- **WHEN** the project sets `roles.builder.skills` to `["tdd"]`
- **THEN** the builder's skills are `tdd` alone

#### Scenario: The builder's tier
- **WHEN** a file sets `roles.builder.tier`
- **THEN** every command fails saying the proposer picks the builder's tier

### Requirement: Skills a prompt names are required

When settings load, each role's skills SHALL include every bundled skill its prompt names in backticks. A role that leaves one out SHALL be an error naming the role and the skill.

#### Scenario: A required skill is left out
- **WHEN** a file sets `roles.triager.skills` to `["how"]`
- **THEN** every command fails, saying the triager's prompt names `triage-issue`

### Requirement: Limits

`limits.fixes` SHALL be the number of fix steps for a failing check, `limits.lead_steps` the number of lead calls that may run a step, `limits.files` the number of changed files above which a change is at least `merge`, and `limits.lines` the number of changed lines (added plus removed) above which it is. Each SHALL be at least 1, else an error naming the key. The defaults SHALL be `fixes` 2, `lead_steps` 6, `files` 20 and `lines` 600.

#### Scenario: A limit of zero
- **WHEN** a file sets `limits.fixes` to 0
- **THEN** every command fails, naming `limits.fixes`

#### Scenario: A zero file limit
- **WHEN** a file sets `limits.files` to 0
- **THEN** every command fails, naming `limits.files`

#### Scenario: Defaults
- **WHEN** no file sets `limits`
- **THEN** `fx settings` shows `files` 20 and `lines` 600

### Requirement: Keeping attempts

`keepAttempts` SHALL be a boolean, `true` by default. When `true`, factory records and pins the commit of each propose, build and fix attempt; when `false` it does neither.

#### Scenario: Default
- **WHEN** no settings file sets `keepAttempts`
- **THEN** `fx settings` shows `true`, marked as factory's
