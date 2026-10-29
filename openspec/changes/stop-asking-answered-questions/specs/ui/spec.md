## MODIFIED Requirements

### Requirement: Answer needs-info questions

For an issue whose latest triage verdict is needs info and still matches the issue, the issue reader SHALL show its questions. A verdict no longer matches once the issue's description or comments have changed since it was written, as `fx` reports with `stale`; `GET /api/issues` SHALL then return no questions for the issue, and the reader SHALL show no question form. A question with options SHALL show them as one choice each, with the recommended one marked and preselected; a question without options SHALL show a text box. Submit SHALL be enabled only when every question has an answer, and SHALL post one comment with every question and its answer through `POST /api/issues/:n/answers`, which SHALL refuse a count of answers that differs from the stored questions. The label and verdict SHALL stay as they are.

#### Scenario: Pick and submit
- **WHEN** the person opens a needs-info issue with two questions, changes one pick and submits
- **THEN** one comment is posted with both questions and the chosen answers

#### Scenario: Open question
- **WHEN** a question has no options
- **THEN** Submit stays disabled until text is typed in its box

#### Scenario: Questions have changed
- **WHEN** answers are posted whose count differs from the latest verdict's questions
- **THEN** the route refuses and nothing is posted

#### Scenario: Answered questions go away
- **WHEN** the person submits answers to #12 and the list reloads, or the page is reloaded
- **THEN** #12 comes back with no questions and the reader shows no question form, while its label and verdict are unchanged
