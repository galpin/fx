## ADDED Requirements

### Requirement: An optional fx skill

`fx init` SHALL offer to write the fx skill, which teaches agents to build with fx, to `.claude/skills/fx/SKILL.md`, copied from the binary without running a bot, and set `fxSkill` to it. Accepting SHALL also add a two-line pointer to the skill to `AGENTS.md`, creating the file when it is absent, and SHALL NOT add it when `AGENTS.md` already holds it. Declining SHALL NOT stop init, SHALL be recorded as `"fxSkill": null`, and a `null` SHALL count as declined.

#### Scenario: Accepted
- **WHEN** the person accepts the fx skill
- **THEN** `.claude/skills/fx/SKILL.md` exists, `AGENTS.md` points to it, and the settings have `fxSkill`

#### Scenario: Pointer already there
- **WHEN** `AGENTS.md` already holds the pointer and the person accepts
- **THEN** `AGENTS.md` is unchanged

#### Scenario: Declined
- **WHEN** the person declines the fx skill
- **THEN** init goes on, nothing is written for it, and the settings have `"fxSkill": null`

## MODIFIED Requirements

### Requirement: The setup lands as one commit

`fx init` SHALL write `.factory/settings.jsonc` with the confirmed checks and whatever was accepted in a worktree on the branch `fx/setup`, and ask `Merge? [y]es / [l]ater`. It SHALL commit only `.factory/settings.jsonc`, `openspec/`, `.claude/skills/verify` when the verify skill was accepted, and `.claude/skills/fx` and `AGENTS.md` when the fx skill was accepted, and SHALL land only when something was accepted. Yes SHALL land one commit, `chore: set up factory`, directly on the current branch without a pull request, and never push. The setup SHALL NOT be a change in the event log.

#### Scenario: Merged
- **WHEN** the person answers `y`
- **THEN** the current branch has one new commit `chore: set up factory` holding the settings file and what was accepted, and nothing is pushed

#### Scenario: Stray files
- **WHEN** setup or check output, or an unaccepted file the bot wrote, lands in the worktree
- **THEN** the commit does not contain it

#### Scenario: Skill run fails
- **WHEN** the skill run fails and nothing else was accepted
- **THEN** init lands nothing

#### Scenario: Later
- **WHEN** the person answers `l`
- **THEN** init exits `0`, and the next `fx init` asks again

### Requirement: Running again offers what is missing

`fx init` SHALL offer only what is still missing, and SHALL say so when everything is set up.

#### Scenario: Nothing missing
- **WHEN** the repository has settings with checks, `openspec/`, every label, and `verify` and `fxSkill` settings
- **THEN** init prints that everything is set up and changes nothing

#### Scenario: Only the optional skill is missing
- **WHEN** everything is set up except the verify skill or the fx skill
- **THEN** init offers only the missing skills, and a refusal ends init without error
