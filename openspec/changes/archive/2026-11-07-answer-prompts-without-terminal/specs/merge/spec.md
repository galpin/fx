## ADDED Requirements

### Requirement: Merging without a prompt

`fx merge <n> --yes` SHALL answer `Merge?` with yes after the rebase, checks and verify, using the shown commit message. It SHALL NOT choose `open`, `edit message` or `revise`.

#### Scenario: Yes
- **WHEN** #12 is ready and an agent runs `fx merge 12 --yes` with stdin not a terminal
- **THEN** fx lands the change with its commit message
