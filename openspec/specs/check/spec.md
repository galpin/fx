# check Specification

## Purpose
TBD - created by archiving change check-pi-skills. Update Purpose after archive.

## Requirements

### Requirement: Each agent's skills

`fx check` SHALL list each skill fx needs with a column for each of `claude`, `codex` and `pi` whose command is on PATH, saying `ok` when that agent can load the skill and `missing` when it can't. When none of the three is on PATH, it SHALL show all three columns and say so. It SHALL exit non-zero when any shown column has a skill missing.

pi SHALL be counted as having a skill when `<skill>/SKILL.md` is in the repository's `.pi/skills` or `.agents/skills`, in `~/.pi/agent/skills` or `~/.agents/skills`, or when `skills/<skill>/SKILL.md` is somewhere under `~/.pi/agent/git` or `~/.pi/agent/npm`.

#### Scenario: pi installed with pstack and ponytail but not OpenSpec
- **WHEN** `pi` is on PATH, pstack and ponytail are installed with `pi install`, and OpenSpec's skills are in no folder pi reads
- **THEN** the `pi` column says `ok` for the pstack and ponytail skills and `missing` for the OpenSpec ones, and `fx check` fails

#### Scenario: OpenSpec set up for pi
- **WHEN** `openspec init --tools pi` has written OpenSpec's skills into the repository's `.pi/skills`
- **THEN** the `pi` column says `ok` for them

#### Scenario: pi not on PATH
- **WHEN** `claude` is on PATH and `pi` is not
- **THEN** there is no `pi` column

#### Scenario: No agent on PATH
- **WHEN** none of `claude`, `codex` and `pi` is on PATH
- **THEN** all three columns are shown, after a line saying none is on PATH

### Requirement: Verify skill hints

When the repository has a verify skill, `fx check` SHALL say to copy it into `.claude/skills` when it isn't there, for Claude Code, and into `.agents/skills` when it isn't there, for Codex and pi.

#### Scenario: Verify skill only for Claude Code
- **WHEN** the only verify skill is in `.claude/skills`
- **THEN** `fx check` says Codex and pi read `.agents/skills` and to copy it there

### Requirement: OpenSpec only where it's used

`fx check` SHALL list OpenSpec's skills and the `openspec` tool, and count them when missing, only in a repository with an `openspec` folder. Without one, it SHALL leave them out and say the repository doesn't use OpenSpec.

#### Scenario: No openspec folder
- **WHEN** the repository has no `openspec` folder, and neither OpenSpec's skills nor the `openspec` CLI are installed
- **THEN** `fx check` lists no OpenSpec skill or tool, says the repository doesn't use OpenSpec, and passes when everything else is there

#### Scenario: openspec folder without the CLI
- **WHEN** the repository has an `openspec` folder and the `openspec` CLI isn't on PATH
- **THEN** `fx check` says `openspec` is missing and fails
