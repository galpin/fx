## MODIFIED Requirements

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
