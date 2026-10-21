## MODIFIED Requirements

### Requirement: fx merge

`fx merge <n>` SHALL refuse a change that is not ready. It SHALL rebase the change onto its base branch, run the checks and verify again, show the commit message, and ask `Merge? [y]es / [e]dit message / [r]evise / [l]ater`. Revise SHALL ask what should change and send the notes to the builders.

#### Scenario: Not ready
- **WHEN** a person runs `fx merge 12` while #12 is building
- **THEN** fx refuses and says how to carry the change on

#### Scenario: Revising at the merge stop
- **WHEN** the person answers `r` and says what should change
- **THEN** the notes go to the builders and the change is not merged
