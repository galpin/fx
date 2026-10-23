## ADDED Requirements

### Requirement: Lines written before the rename still load

Reading the logs SHALL accept the event type `shaped`, the stage `shape` and the role `shaper` in lines already written, as `proposed`, `propose` and `proposer`. New lines SHALL use the new names. Settings SHALL NOT accept `shaper`.

#### Scenario: An old log
- **WHEN** `events.jsonl` holds a `shaped` event and an attempt with stage `shape` and role `shaper`, and `costs.jsonl` holds the same stage and role
- **THEN** the change loads as proposed, and no command fails on those lines
