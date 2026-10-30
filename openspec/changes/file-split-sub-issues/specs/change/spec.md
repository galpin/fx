## MODIFIED Requirements

### Requirement: Split at proposing

When the proposer finds one ask too big for one change, factory SHALL log the split, label the issue `fx: split`, comment with the proposed sub-issues in order, and drop the change. It SHALL then ask `File N sub-issues? [y]es / [n]o`, listing `no` first so an unattended run files nothing; yes SHALL file them as `fx split` does.

#### Scenario: Too big
- **WHEN** the proposer reports a split
- **THEN** the issue gets `fx: split` and a comment, the split is in the log, and the change is gone

#### Scenario: Filing offered
- **WHEN** the proposer reports a split of three and the person answers yes
- **THEN** three sub-issues of the issue are filed
