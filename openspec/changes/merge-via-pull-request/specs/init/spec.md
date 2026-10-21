## MODIFIED Requirements

### Requirement: The setup lands as one commit

`fx init` SHALL write `.factory/settings.jsonc` with the confirmed checks and whatever was accepted in a worktree on the branch `fx/setup`, and ask `Merge? [y]es / [l]ater`. It SHALL commit only `.factory/settings.jsonc`, `openspec/`, and `.claude/skills/verify` when the skill was accepted, and SHALL land only when something was accepted. Yes SHALL land one commit, `chore: set up factory`, directly on the current branch without a pull request, and never push. The setup SHALL NOT be a change in the event log.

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
