## ADDED Requirements

### Requirement: The decision shows in the page

`GET /api/issues` and `GET /api/runs` rows SHALL carry `decision`, the current `spec`, `human`, reasons and floors, or `null` when there is none. The Issues reader and the Running card SHALL show it, and the activity feed SHALL describe a `judged` event as "judged: spec {spec}, human {human}".

#### Scenario: A judged change
- **WHEN** #12 has a `judged` event with `human` `merge`
- **THEN** its rows carry that decision and the page shows `merge` with its reason

#### Scenario: No decision
- **WHEN** #12 has an old verdict without a decision
- **THEN** its row has `"decision": null` and the page shows nothing for it

#### Scenario: The feed
- **WHEN** a `judged` event reaches the feed
- **THEN** the line reads "judged: spec no, human merge"
