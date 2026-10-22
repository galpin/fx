## MODIFIED Requirements

### Requirement: Running evals

`just eval [case...]` SHALL run each named case, or every case when none is named, with real agents, and SHALL NOT be part of `just check`. For each case the runner SHALL copy `project/` into a temporary directory and commit it, serve the case's issue as issue 1 through the fake `gh`, set `FACTORY_HOME` to a temporary directory holding a copy of the person's `~/.factory/settings.jsonc`, run `fx triage 1`, and then run `fx go 1` with `FACTORY_YES=1` unless the case expects `needs_info`.

#### Scenario: Named cases only
- **WHEN** the person runs `just eval vague`
- **THEN** only the `vague` case runs and one row is appended

#### Scenario: All cases
- **WHEN** the person runs `just eval`
- **THEN** every case under `evals/` runs

#### Scenario: Unknown case
- **WHEN** the person names a case that does not exist
- **THEN** the runner stops before running anything and lists the cases that exist

#### Scenario: Hidden files stay hidden
- **WHEN** a case runs
- **THEN** `hidden/` is not in the repository any bot works in until grading begins

### Requirement: Grading

A case SHALL pass only if the triage verdict recorded in the event log equals the expected one. A case expected to be `ready` SHALL also pass only if the issue ends merged, and the check command exits 0 in the merged repository after `hidden/` is copied over it. A case expecting `needs_info` SHALL pass on the verdict alone.

#### Scenario: Needs info matches
- **WHEN** a case expects `needs_info` and triage returns `needs_info`
- **THEN** the case passes and `fx go` is not run

#### Scenario: Merged but the check fails
- **WHEN** the verdict matches and the issue merges but the check command fails with `hidden/` in place
- **THEN** the case fails

#### Scenario: A stage errors
- **WHEN** `fx` exits non-zero before the case finishes
- **THEN** the case fails, a row is still written from what the logs show, and the remaining cases still run
