## ADDED Requirements

### Requirement: Listing open sessions

`fx ui` SHALL serve `GET /api/explore`, returning one summary for each open session that is not closing: `key` (`#{n}` once the session has a parent, otherwise its draft key), `number` (null until the parent exists), `title`, `busy`, `drafts` (the count of unfiled Next drafts) and `usd`. A session kept under both a draft key and an issue number SHALL be listed once. With none open it SHALL return an empty list.

#### Scenario: Two sessions
- **WHEN** one session is open on #30 and another was begun from an idea
- **THEN** `GET /api/explore` returns two summaries, `#30` with its number and `d1` with a null number

#### Scenario: Parent created
- **WHEN** a session begun as `d1` has filed and now has a parent
- **THEN** it is listed once, with the parent's key and number

#### Scenario: Closed
- **WHEN** a session is closed with `DELETE`
- **THEN** it is no longer listed

#### Scenario: Drafts
- **WHEN** a session has three unfiled drafts
- **THEN** its summary has `drafts` 3
