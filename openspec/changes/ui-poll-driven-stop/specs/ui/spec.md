## ADDED Requirements

### Requirement: Reload quickly while a stopped run is held

The page SHALL reload the issues and runs every 60 seconds and on window focus. While any run is `driven` and has a `stop`, it SHALL reload every 3 seconds instead, and SHALL return to every 60 seconds once no run is. This lets the agent panel show its buttons soon after the process lets go of a stopped change.

#### Scenario: Held at a stop
- **WHEN** a run is `driven` with a `stop`, and 3 seconds pass
- **THEN** the page has reloaded the runs again

#### Scenario: Process lets go
- **WHEN** the reload shows that run with `driven: false`
- **THEN** the agent panel shows its buttons, and the page goes back to reloading every 60 seconds
