## ADDED Requirements

### Requirement: Merge started event

When the person chooses merge, factory SHALL log `merge_started` before the merge begins. Folding it SHALL give a merging step in the merge lane with no stop, until `merged` or another event moves the change on. A log with no `merge_started` SHALL fold as before.

#### Scenario: Merge started, then merged
- **WHEN** a change at the merge stop gets `merge_started` and then `merged`
- **THEN** the step between them is merging with no stop, and after `merged` the change is gone

#### Scenario: Merge started, then a failure
- **WHEN** `merge_started` is followed by a failed check, or by `failed`
- **THEN** the change goes to the fix step, or to failed, and is no longer merging
