## MODIFIED Requirements

### Requirement: fx drop

`fx drop <n>` SHALL ask to confirm, then remove the change's worktree and branch, remove factory's stage labels, `fx: queued` and `fx: needs you`, and record the drop. It SHALL keep the issue open with its triage, keep the costs, and refuse without a terminal. A change whose issue no longer exists on GitHub SHALL still be dropped: the worktree, if present, and the branch are removed, the label step is skipped and the drop is recorded. A label failure for any other reason SHALL be reported.

#### Scenario: Dropping
- **WHEN** the person confirms `fx drop 12`
- **THEN** #12's worktree and branch are gone and #12 has no `fx:` stage label

#### Scenario: Orphaned change
- **WHEN** #12's issue was deleted on GitHub and its worktree pruned, and the person drops #12's change
- **THEN** the drop is recorded and the change leaves the live set

#### Scenario: GitHub unreachable
- **WHEN** the labels cannot be removed because `gh` fails with a network error
- **THEN** Drop reports the error
