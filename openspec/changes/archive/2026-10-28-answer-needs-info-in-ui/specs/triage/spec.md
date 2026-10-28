## ADDED Requirements

### Requirement: Answers comment is shared

The comment that answers a needs-info verdict's questions SHALL be built in one place, naming each question with its answer under an **Answers** heading and carrying no factory signature, and both the terminal flow and the UI SHALL use it.

#### Scenario: Two questions answered
- **WHEN** the questions "Which store?" and "Keep old data?" are answered "SQLite" and "yes"
- **THEN** the comment lists `1. Which store?` with `> SQLite` and `2. Keep old data?` with `> yes`
