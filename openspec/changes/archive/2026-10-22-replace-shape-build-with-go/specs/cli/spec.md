## MODIFIED Requirements

### Requirement: Changes are named by issue number

Every command that acts on a change SHALL take the change's issue number and nothing else. One issue SHALL have at most one live change.

#### Scenario: A command takes an issue number
- **WHEN** a person runs `fx go 12`
- **THEN** fx acts on the live change of issue #12

### Requirement: One driver per change

A command that drives a change SHALL hold an OS file lock on the change's lock file for as long as it runs. A second command that would drive the same change SHALL refuse with the holder's process id and exit `1`.

#### Scenario: Two drivers
- **WHEN** `fx go 12` runs and a person runs `fx go 12` in another terminal
- **THEN** the second refuses, naming the first's process id
