## ADDED Requirements

### Requirement: The merge is logged before it starts

Choosing merge, at the **Merge?** prompt, with `fx merge N` or in the UI, SHALL log `merge_started` before the fetch and rebase. A merge interrupted after that SHALL be carried on by `fx merge N`, `fx go N` or the UI's Merge, which SHALL run the merge without asking **Merge?** again.

#### Scenario: Merging in the UI
- **WHEN** the person chooses Merge in the UI
- **THEN** `merge_started` is logged before the rebase begins

#### Scenario: A merge was interrupted
- **WHEN** a change has `merge_started` and no `merged`, and nothing holds its lock
- **THEN** `fx merge N` lands it without the prompt
