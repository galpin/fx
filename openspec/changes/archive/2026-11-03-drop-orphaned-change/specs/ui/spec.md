## ADDED Requirements

### Requirement: Dropping an orphaned change

The `drop` action of `POST /api/runs/:n/decide` SHALL NOT need the issue to exist on GitHub. The agent view SHALL stop listing the change once the drop is recorded.

#### Scenario: Issue deleted
- **WHEN** #12's issue was deleted on GitHub and the page posts `{ "action": "drop" }`
- **THEN** the response succeeds and #12 leaves the Agents view
