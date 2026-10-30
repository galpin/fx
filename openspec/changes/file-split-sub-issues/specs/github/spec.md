## ADDED Requirements

### Requirement: Sub-issues through gh api

`gh` has no sub-issue command, so factory SHALL link a filed issue to its parent with `gh api`: read the child's database id, then post it as `sub_issue_id` to the parent's `sub_issues` endpoint. A failure of either call SHALL NOT fail the filing.

#### Scenario: Linking
- **WHEN** factory files a sub-issue of #12
- **THEN** it posts the child's id to `issues/12/sub_issues`
