## ADDED Requirements

### Requirement: CLI tests fail rather than hang
A CLI test that runs `fx` through the test sandbox SHALL fail if `fx` has not exited within 60 seconds. The failure SHALL kill `fx` and every process it started, and SHALL report the arguments and the stdout and stderr received so far.

#### Scenario: fx stalls
- **WHEN** `fx` and its scripted agent wait on each other during a test
- **THEN** the test fails after 60 seconds, neither process is left running, and the failure message shows the arguments and any output received

#### Scenario: fx finishes in time
- **WHEN** `fx` exits within the limit
- **THEN** the test receives its exit status, stdout and stderr as before
