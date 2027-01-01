# merge-notice Specification

## Purpose
TBD - created by archiving change merge-notice-same-space. Update Purpose after archive.

## Requirements

### Requirement: fx merge tells the starter in the change's space

After merging an issue's change in herdr, `fx merge` SHALL send the merge notice to the terminal recorded as the change agent's `fx.from` only when that terminal is live, is not the terminal running the merge, and has the same `herdr.space` label as the change agent. Otherwise it SHALL send no notice, and the merge SHALL still complete.

#### Scenario: Starter in the same space
- **WHEN** the person merges a change whose change agent was started from a live terminal in the change agent's space
- **THEN** fx sends that terminal `#<n> merged as <subject>` and says it told it

#### Scenario: Starter in another space
- **WHEN** the person merges a change whose change agent was started from a live terminal in a different herdr space
- **THEN** fx sends that terminal nothing

#### Scenario: Merge run by the starter
- **WHEN** the merge runs in the terminal that started the change
- **THEN** fx sends no notice
