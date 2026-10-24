## MODIFIED Requirements

### Requirement: fx merge

`fx merge <n>` SHALL refuse a change that is not ready. It SHALL rebase the change onto the base branch as it stands on `origin`, run the checks and verify again, show the commit message, and ask `Merge? [y]es / [o]pen / [e]dit message / [r]evise / [l]ater`.

#### Scenario: Not ready
- **WHEN** a person runs `fx merge 12` while #12 is building
- **THEN** fx refuses and says how to carry the change on

#### Scenario: Work landed on the base meanwhile
- **WHEN** a commit reaches the base on `origin` after the change was built
- **THEN** the change is rebased onto it and that commit survives the merge

#### Scenario: Revising at the merge stop
- **WHEN** the person answers `r` and says what should change
- **THEN** the notes go to the builders and the change is not merged

## ADDED Requirements

### Requirement: Open the pull request from a confirmation

`Approve?`, the checkpoint `Go on?` and `Merge?` SHALL offer `[o]pen` as the second choice, after yes, when the change has a pull request. Choosing it SHALL open the pull request in the person's default browser with `gh`, then ask the same question again, without changing the change's state or recording an event. When the change has no pull request, the choice SHALL NOT be offered. When `gh` fails, fx SHALL say so and ask again. `fx init`'s `Merge?` SHALL NOT offer it.

#### Scenario: Open, then answer
- **WHEN** fx asks `Merge?` for a change with a pull request and the person answers `o`, then `l`
- **THEN** `gh pr view <url> --web` runs, `Merge?` is asked a second time, and the second answer is taken

#### Scenario: Offered at every pull request confirmation
- **WHEN** fx asks `Approve?` or `Go on?` for a change with a pull request
- **THEN** the prompt lists `[o]pen` right after `[y]es`

#### Scenario: No pull request
- **WHEN** fx asks a confirmation for a change with no pull request
- **THEN** the prompt does not list `[o]pen`

#### Scenario: Unattended
- **WHEN** `FACTORY_YES` is set
- **THEN** the first choice, yes, is taken and no browser opens
