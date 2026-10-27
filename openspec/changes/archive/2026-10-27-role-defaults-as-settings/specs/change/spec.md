## MODIFIED Requirements

### Requirement: Checks and fixes

factory SHALL run the checks itself, in order, in the worktree, stopping at the first failure. A failure SHALL get up to `limits.fixes` fix steps (default 2), the last on the `strong` tier, before the lead decides.

#### Scenario: A test fails twice
- **WHEN** `limits.fixes` is 2 and the checks fail after the build and after the first fix
- **THEN** factory runs a second fix on `strong`

#### Scenario: One fix allowed
- **WHEN** `limits.fixes` is 1 and the checks fail after the build
- **THEN** factory runs one fix on `strong`, and the lead decides if it fails again

### Requirement: The lead

The lead SHALL be called when a step is stuck, checks fail after `limits.fixes` fixes, or a finding stays open. It SHALL choose one tool the change's state allows: `run_step`, `waive_finding`, `ask_you` or `give_up`. Up to `limits.lead_steps` calls (default 6) MAY run a step; after that it SHALL only be offered `ask_you` and `give_up`. `give_up` SHALL label the issue `fx: failed`, print the reason, and exit `1`, keeping the worktree.

#### Scenario: The lead asks
- **WHEN** the lead calls `ask_you` with options
- **THEN** factory asks the person in the terminal, with the recommended option marked, and gives the answer to the lead

#### Scenario: The lead's steps are used
- **WHEN** the lead has made `limits.lead_steps` calls
- **THEN** it is offered only `ask_you` and `give_up`
