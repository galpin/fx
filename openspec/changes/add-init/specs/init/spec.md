## ADDED Requirements

### Requirement: fx init checks the tools

`fx init` SHALL check that `gh` is signed in, that the agent starts, and that `origin` is on GitHub, and stop with the reason when one is not.

#### Scenario: gh signed out
- **WHEN** `gh auth status` fails
- **THEN** `fx init` says to run `gh auth login` and exits `1`

### Requirement: Finding the checks

The verifier SHALL read `AGENTS.md`, `CLAUDE.md`, the README, `.github/workflows/` and the build files, and propose a `setup` command and named checks in order, each with where it found it. factory SHALL run them once in a clean worktree, show any failure, and ask the person to confirm or edit them.

#### Scenario: A failing check
- **WHEN** a proposed check fails on the clean worktree
- **THEN** factory shows its output and asks the person to fix or drop it before going on

### Requirement: What factory needs

`fx init` SHALL set up OpenSpec when the repository has none, and create factory's labels on GitHub. Each SHALL ask first, and turning one down SHALL stop `fx init` with the reason.

#### Scenario: Labels declined
- **WHEN** the person declines the labels
- **THEN** `fx init` says factory keeps each issue's stage in its labels and exits `1`

### Requirement: The verify skill

`fx init` SHALL offer a verify skill written by the verifier, and say what is lost without one.

#### Scenario: Declined
- **WHEN** the person declines the verify skill
- **THEN** `verify` stays unset and init carries on

### Requirement: The setup lands as one commit

`fx init` SHALL write `.factory/settings.jsonc` with the confirmed checks and whatever was accepted, in a worktree, and ask `Merge? [y]es / [l]ater`. Yes SHALL land it as one commit, `chore: set up factory`, as `fx merge` does. Running `fx init` again SHALL offer only what is still missing.

#### Scenario: Run twice
- **WHEN** the setup merged and the person runs `fx init` again
- **THEN** it reports that everything is set up and changes nothing
