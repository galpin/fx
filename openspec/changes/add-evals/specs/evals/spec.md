## ADDED Requirements

### Requirement: Eval cases

Each case SHALL live in `evals/<case>/` with a `project/` to copy, a `case.json` holding the issue, the expected triage verdict and the check command, and a `hidden/` directory of files used only for grading.

#### Scenario: Hidden files
- **WHEN** a case runs
- **THEN** no bot can read its `hidden/` files

### Requirement: Running evals

`just eval [case...]` SHALL run each named case, or all of them, end to end with the person's configured agents and a fake `gh`, without a person, and SHALL never touch GitHub or the person's repositories.

#### Scenario: One case
- **WHEN** a person runs `just eval reminders-twice`
- **THEN** that case triages, shapes, builds and merges in a temporary directory, and is graded

### Requirement: Grading

A case SHALL pass when its triage verdict matches, and, for a case expected to merge, its check passes on the merged result with the hidden files in place.

#### Scenario: The fix works
- **WHEN** the merged result passes the hidden test
- **THEN** the case passes

### Requirement: Results

Every run SHALL append one row per case to `evals/results.tsv`: time, factory's commit, case, pass, verdict, final stage, cost and seconds.

#### Scenario: A run
- **WHEN** `just eval` finishes
- **THEN** `evals/results.tsv` has a new row for each case

### Requirement: Unattended prompts

With `FACTORY_YES=1`, every prompt SHALL take yes, or the recommended option, without reading the terminal.

#### Scenario: Approval in an eval
- **WHEN** an eval reaches the approval prompt
- **THEN** factory approves and builds without waiting
