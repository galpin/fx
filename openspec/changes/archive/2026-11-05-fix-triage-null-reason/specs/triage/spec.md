## ADDED Requirements

### Requirement: A null reason is a missing reason
Triage SHALL read a verdict whose `reason` is null as having an empty reason, the same as a verdict without a `reason`. The triager's role SHALL show `reason` as `"<...>" | null`.

#### Scenario: Null reason on a ready verdict
- **WHEN** the triager gives a `ready` verdict with `"reason": null`
- **THEN** the report parses and the verdict is valid

#### Scenario: Null reason on explore
- **WHEN** the triager gives `explore` with `"reason": null`
- **THEN** the verdict is rejected like an `explore` without a reason
