# stage-agents Specification

## Purpose
Lets a change's proposal and its build each be done by a different agent, and so a different model, chosen in git config.

## Requirements

### Requirement: An agent for each stage

fx SHALL start the agent named by `git config fx.proposeAgent` to propose a change and the agent named by `git config fx.buildAgent` to build it. Each setting SHALL fall back to `fx.agent`, then to `claude`. `fx:go --agent <name>` SHALL name the agent for both stages, whatever the settings say.

#### Scenario: Propose agent set
- **WHEN** `fx.proposeAgent` is `opus`, the repository has an `openspec` folder, and the person starts an issue that triage marked `spec: yes`
- **THEN** fx starts `opus` as the issue's change agent

#### Scenario: Settings unset
- **WHEN** neither `fx.proposeAgent` nor `fx.buildAgent` is set
- **THEN** fx starts the agent named by `fx.agent`, or `claude`, and that one session proposes and builds

#### Scenario: Agent named on go
- **WHEN** the person starts an issue with `--agent codex` and both settings name other agents
- **THEN** fx starts `codex`, and `codex` proposes and builds in one session

#### Scenario: Unknown agent
- **WHEN** the setting for the stage about to start names an agent fx has no command for
- **THEN** fx refuses, and says how to set the command with `git config fx.agents.<agent>`

### Requirement: The build agent starts a change that has no proposal

When a change will have no proposal, fx SHALL start the build agent, not the propose agent. A change has no proposal when the repository has no `openspec` folder, when the latest triage says `spec: no` or `spec: n/a`, when it is a yolo change, or when it is in poteto mode.

#### Scenario: Triage said no spec
- **WHEN** `fx.proposeAgent` is `opus`, `fx.buildAgent` is `sonnet`, and the issue's latest triage says `spec: no`
- **THEN** fx starts `sonnet`

#### Scenario: Yolo change
- **WHEN** the same settings hold and the person starts the issue with `--yolo`
- **THEN** fx starts `sonnet`

#### Scenario: No openspec folder
- **WHEN** the same settings hold and the repository has no `openspec` folder
- **THEN** fx starts `sonnet`

#### Scenario: Poteto mode
- **WHEN** the same settings hold, triage said `spec: yes`, and the person starts the issue with `--poteto`
- **THEN** fx starts `sonnet`

### Requirement: Approval hands the change to the build agent

When the propose agent and the build agent differ, the proposing agent SHALL hand the change over once the person approves the proposal: the issue is marked `building`, the proposing agent's session ends, and the build agent starts in the same worktree, in a fresh session whose first prompt holds the issue and the approved proposal and tells it to build, not to propose again. The build agent SHALL take the proposing agent's place as the issue's change agent, for `fx:review`, `fx:issues`, `fx:merge` and `fx:drop`.

When the two are the same agent, the session that proposed SHALL carry on and build, with no second session.

#### Scenario: Handover in herdr
- **WHEN** `opus` proposed issue 43 in herdr, `fx.buildAgent` is `sonnet`, and the person approves the proposal
- **THEN** issue 43 is labelled `building`, `opus`'s terminal ends, and `sonnet` starts in issue 43's worktree with the proposal and the issue as its first prompt

#### Scenario: Handover outside herdr
- **WHEN** the same happens outside herdr
- **THEN** fx prints the command that starts `sonnet` with that prompt, and the proposing agent gives it to the person and tells them its own session is finished

#### Scenario: Same agent for both stages
- **WHEN** both stages resolve to the same agent and the person approves the proposal
- **THEN** the issue is labelled `building` and the same session builds

#### Scenario: A review goes to the build agent
- **WHEN** the build agent has taken over issue 43 in herdr and a review of it has findings
- **THEN** fx sends the findings to the build agent's terminal

### Requirement: Starting an approved change again starts the build agent

When the person starts an issue whose branch already has a proposal and which is no longer labelled `proposed`, fx SHALL start the build agent, with the approved proposal in its first prompt. While the issue is labelled `proposed`, fx SHALL start the propose agent.

#### Scenario: Handover interrupted
- **WHEN** a handover ended the proposing agent but the build agent never started, and the person runs `fx:go` on the issue again
- **THEN** fx starts the build agent with the approved proposal and the issue as its first prompt

#### Scenario: Proposal still waiting for approval
- **WHEN** the proposing agent's session was closed while the issue was labelled `proposed`, and the person runs `fx:go` on it again
- **THEN** fx starts the propose agent
