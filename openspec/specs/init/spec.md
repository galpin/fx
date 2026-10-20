# init Specification

## Purpose
TBD - created by archiving change add-init. Update Purpose after archive.

## Requirements

### Requirement: The environment is checked first

`fx init` SHALL stop before changing anything when `gh` is not signed in, the coding agent does not start, or `origin` is not on GitHub. It SHALL print the reason and what to run.

#### Scenario: gh is signed out
- **WHEN** a person runs `fx init` and `gh auth status` fails
- **THEN** fx prints that gh is not signed in, says to run `gh auth login`, and exits `1`

### Requirement: The verifier finds the checks

The verifier SHALL read `AGENTS.md`, `CLAUDE.md`, the README, `.github/workflows/` and the build files, work read-only, and propose a `setup` command and named checks in order, each with where it was found.

#### Scenario: A proposal
- **WHEN** the repository's README says to run `npm test`
- **THEN** init shows a check `test: npm test` with the README as its source

### Requirement: The checks run once before they are accepted

`fx init` SHALL run the setup command and the checks in order on a clean worktree of the current branch. For a failing check it SHALL show the failure and ask the person to fix or drop it before going on.

#### Scenario: A check fails
- **WHEN** a proposed check fails in the clean worktree
- **THEN** init shows its output and offers **fix** or **drop**, and does not go on until the check passes or is dropped

### Requirement: The person confirms the setup and checks

`fx init` SHALL show the setup and checks and ask the person to confirm or edit them before it writes anything.

#### Scenario: Edited
- **WHEN** the person edits a check's command
- **THEN** the settings file holds the edited command

### Requirement: Factory's needs are set up, each after asking

`fx init` SHALL ask before it runs `openspec init` when the repository has no `openspec/` directory, and before it creates factory's labels on GitHub: every `fx:` stage label, `fx: needs you`, and the kind labels. Labels SHALL be created at once with `gh label create --force`. A refusal SHALL stop init with the reason.

#### Scenario: OpenSpec turned down
- **WHEN** the person declines OpenSpec
- **THEN** init stops, says factory needs it, and writes nothing to the repository

### Requirement: An optional verify skill

`fx init` SHALL offer a verify skill, written by the verifier with the `create-verification-skill` skill into `.claude/skills/verify/`, and set `verify` to it. The offer SHALL say what is lost without one. Declining SHALL NOT stop init.

#### Scenario: Declined
- **WHEN** the person declines the verify skill
- **THEN** init goes on, and the settings file has no `verify`

### Requirement: The setup lands as one commit

`fx init` SHALL write `.factory/settings.jsonc` with the confirmed checks and whatever was accepted in a worktree on the branch `fx/setup`, and ask `Merge? [y]es / [l]ater`. Yes SHALL land one commit, `chore: set up factory`, on the current branch the way `fx merge` lands a change, and never push. The setup SHALL NOT be a change in the event log.

#### Scenario: Merged
- **WHEN** the person answers `y`
- **THEN** the current branch has one new commit `chore: set up factory` holding the settings file and what was accepted, and nothing is pushed

#### Scenario: Later
- **WHEN** the person answers `l`
- **THEN** init exits `0`, and the next `fx init` asks again

### Requirement: Running again offers what is missing

`fx init` SHALL offer only what is still missing, and SHALL say so when everything is set up.

#### Scenario: Nothing missing
- **WHEN** the repository has settings with checks, `openspec/`, every label and a `verify` setting
- **THEN** init prints that everything is set up and changes nothing

#### Scenario: Only the optional skill is missing
- **WHEN** everything is set up except the verify skill
- **THEN** init offers the verify skill alone, and a refusal ends init without error
