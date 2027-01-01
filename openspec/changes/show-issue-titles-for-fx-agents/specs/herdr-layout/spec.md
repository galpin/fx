## ADDED Requirements

### Requirement: The agent list shows each issue's title

`fx go` SHALL label the change agent's terminal with the issue's GitHub title, as `fx.title`. The agent list, the agent cards and the selected agent's header SHALL show, after the issue number of a change agent or its reviewer, the `fx.title` of that issue's live change agent. When that agent has no `fx.title`, as one started by an older fx, they SHALL show its terminal title, as before.

#### Scenario: Two agents started with fx go
- **WHEN** the person starts #357 and #359 with `fx go` and the Claude launcher
- **THEN** each entry shows its issue's GitHub title after its number, not "fx"

#### Scenario: An agent started by an older fx
- **WHEN** a change agent's terminal has no `fx.title` label
- **THEN** its entry shows its terminal title without the trailing issue number
