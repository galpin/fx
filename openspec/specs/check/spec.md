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

### Requirement: pi's question tool and herdr bridge

When `pi` is on PATH, `fx check` SHALL report whether pi has the question tool `rpiv-ask-user-question` and the `pi-herdr-ask-user-bridge` extension, saying `ok` for each that is installed and, for each that is missing, what is lost without it and the `pi install` line that installs it. A package SHALL count as installed when its folder is under `~/.pi/agent/npm/node_modules`, where `pi install npm:` puts it, or is a repository folder `~/.pi/agent/git/<host>/<owner>/<name>` named after it, where `pi install git:` puts it. A missing one SHALL NOT make `fx check` fail.

#### Scenario: Both installed
- **WHEN** `pi` is on PATH, `@juicesharp/rpiv-ask-user-question` is under `~/.pi/agent/npm/node_modules`, and `pi-herdr-ask-user-bridge` was installed from git into `~/.pi/agent/git/github.com/wermarter/pi-herdr-ask-user-bridge`
- **THEN** `fx check` says `ok` for both

#### Scenario: Both missing
- **WHEN** `pi` is on PATH and neither package is installed, and every skill and tool fx needs is there
- **THEN** `fx check` warns that pi asks its questions in chat without the question tool and that, in herdr, a pi agent waiting on a question doesn't show as blocked without the bridge, gives each one's `pi install` line, and passes

#### Scenario: pi not on PATH
- **WHEN** `pi` is not on PATH
- **THEN** `fx check` says nothing about pi's question tool or bridge

### Requirement: fx check says whether fx's herdr layout is installed

When `herdr-app` is on PATH, `fx check` SHALL say whether fx's herdr layout and mod are installed in herdr's folder, and whether the installed mod matches this fx's, naming `fx:herdr` when they are missing or differ. It SHALL not fail on either.

#### Scenario: Not installed
- **WHEN** herdr-app is installed and herdr's folder has no `fx-stack` mod
- **THEN** `fx check` says the herdr layout is not installed and to run `fx:herdr`

#### Scenario: Older mod
- **WHEN** the installed `fx-stack` mod differs from the one this fx ships
- **THEN** `fx check` says to run `fx:herdr` to upgrade it
