## MODIFIED Requirements

### Requirement: Approval

After proposing, factory SHALL print the proposal's summary, its estimate and its overlaps, label the issue `fx: proposed` and `fx: needs you`, and ask `Approve? [y]es / [o]pen / [r]evise / [d]rop / [l]ater`. Yes SHALL assign the issue to the person and build. Open SHALL open the pull request and ask again. Revise SHALL ask for notes and propose again. Drop SHALL drop the change. Later SHALL exit.

#### Scenario: Revise
- **WHEN** the person answers `r` with notes
- **THEN** the proposer revises the proposal with those notes and factory asks again
