## ADDED Requirements

### Requirement: Answer needs-info questions

For an issue whose latest triage verdict is needs info, the issue reader SHALL show its questions. A question with options SHALL show them as one choice each, with the recommended one marked and preselected; a question without options SHALL show a text box. Submit SHALL be enabled only when every question has an answer, and SHALL post one comment with every question and its answer through `POST /api/issues/:n/answers`, which SHALL refuse a count of answers that differs from the stored questions. The label and verdict SHALL stay as they are.

#### Scenario: Pick and submit
- **WHEN** the person opens a needs-info issue with two questions, changes one pick and submits
- **THEN** one comment is posted with both questions and the chosen answers

#### Scenario: Open question
- **WHEN** a question has no options
- **THEN** Submit stays disabled until text is typed in its box

#### Scenario: Questions have changed
- **WHEN** answers are posted whose count differs from the latest verdict's questions
- **THEN** the route refuses and nothing is posted
