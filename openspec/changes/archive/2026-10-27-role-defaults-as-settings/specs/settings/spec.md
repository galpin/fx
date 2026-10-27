## MODIFIED Requirements

### Requirement: Known keys only

The keys SHALL be `setup`, `checks`, `verify`, `roles`, `checkpoints`, `agents`, `tiers` and `limits`. An unknown key SHALL be an error naming its file.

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

## ADDED Requirements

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

`limits.fixes` SHALL be the number of fix steps for a failing check, and `limits.lead_steps` the number of lead calls that may run a step. Each SHALL be at least 1, else an error naming the key.

#### Scenario: A limit of zero
- **WHEN** a file sets `limits.fixes` to 0
- **THEN** every command fails, naming `limits.fixes`
