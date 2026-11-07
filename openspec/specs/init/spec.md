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

`fx init` SHALL show the setup and checks and ask the person to confirm or edit them before it writes anything. Only an explicit yes SHALL accept them; end of input SHALL NOT. Edited checks SHALL run in the clean worktree, with the same fix or drop offer, before init goes on. An empty value for the setup command SHALL remove the `setup` key.

#### Scenario: Edited
- **WHEN** the person edits a check's command
- **THEN** the edited check runs in the clean worktree and the settings file holds the edited command

#### Scenario: End of input
- **WHEN** input ends at the confirmation prompt
- **THEN** init writes nothing and says so

#### Scenario: Setup dropped
- **WHEN** the person enters `-` for the setup command
- **THEN** the settings file has no `setup`

### Requirement: Factory's needs are set up, each after asking

`fx init` SHALL ask before it runs `openspec init` when the repository has no `openspec/` directory, and before it creates factory's labels on GitHub: every `fx:` stage label, `fx: needs you`, and the kind labels. Labels SHALL be compared ignoring case, and a label that exists SHALL NOT be created again or recoloured. When the repository has `fx: shaping` and no `fx: proposing`, or `fx: split` and no `fx: parent`, init SHALL rename the old label to the new one with `gh label edit`, under the same confirmation, instead of creating a second label, so issues that carry it keep their stage. When both exist, init SHALL leave both alone. A refusal SHALL stop init with the reason, what was skipped and how to do it by hand.

#### Scenario: OpenSpec turned down
- **WHEN** the person declines OpenSpec
- **THEN** init stops, says factory needs it and to run `openspec init`, and writes nothing to the repository

#### Scenario: A label differs in case
- **WHEN** the repository has a label `Bug`
- **THEN** init does not create `bug` and the label keeps its colour

#### Scenario: An old stage label
- **WHEN** the repository has `fx: shaping`, an issue carries it, and the person agrees
- **THEN** the repository has `fx: proposing` and not `fx: shaping`, and the issue carries `fx: proposing`

#### Scenario: Both stage labels
- **WHEN** the repository has both `fx: shaping` and `fx: proposing`
- **THEN** init renames and creates neither

#### Scenario: The old split label
- **WHEN** the repository has `fx: split` and no `fx: parent`, an issue carries `fx: split`, and the person agrees
- **THEN** the repository has `fx: parent` and not `fx: split`, and the issue carries `fx: parent`

#### Scenario: Both split and parent labels
- **WHEN** the repository has both `fx: split` and `fx: parent`
- **THEN** init renames and creates neither

### Requirement: An optional verify skill

`fx init` SHALL offer a verify skill, written by the verifier with the `create-verification-skill` skill into `.claude/skills/verify/`, and set `verify` to it. The offer SHALL say what is lost without one. Declining SHALL NOT stop init, SHALL be recorded as `"verify": null` in the settings, and a `null` SHALL count as declined, so it is not offered again.

#### Scenario: Declined
- **WHEN** the person declines the verify skill
- **THEN** init goes on, and the settings file has `"verify": null`

#### Scenario: Declined earlier
- **WHEN** the settings have `"verify": null` and nothing else is missing
- **THEN** init prints that factory is set up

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

### Requirement: Init starts only from a repository it can set up

`fx init` SHALL refuse to start, before it changes anything, when the repository has no commit, saying a commit is needed first, and when `git status --porcelain -- .factory` is not empty, saying to commit it first.

#### Scenario: No commits
- **WHEN** a person runs `fx init` in a repository whose `HEAD` is unborn
- **THEN** init says a commit is needed first and exits `1`

#### Scenario: Uncommitted settings
- **WHEN** `.factory/settings.jsonc` has uncommitted changes
- **THEN** init says to commit `.factory` first and exits `1`

### Requirement: A committed setup is never thrown away

Once the setup is committed on `fx/setup`, `fx init` SHALL keep the worktree and the branch when landing fails or the person answers later. When `fx/setup` exists, `fx init` SHALL go straight to landing it and SHALL NOT run the finder or the skill bot.

#### Scenario: Landing blocked
- **WHEN** an untracked file in the checkout blocks the fast-forward
- **THEN** init fails with what to do, and `fx/setup` and its worktree remain

#### Scenario: Resume
- **WHEN** `fx init` runs while `fx/setup` exists
- **THEN** it asks `Merge?` without running any bot
