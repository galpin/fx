## MODIFIED Requirements

### Requirement: Answer needs-info questions

For an issue whose latest triage verdict is needs info, the issue reader SHALL show its questions, except while triage is running on the issue. A question with options SHALL show them as one choice each, with the recommended one marked and preselected; a question without options SHALL show a text box. Submit SHALL be enabled only when every question has an answer, and SHALL post one comment with every question and its answer through `POST /api/issues/:n/answers`, which SHALL refuse a count of answers that differs from the stored questions. When the answers are posted, the page SHALL then triage the issue as the Triage action does, so the new verdict replaces the questions; if posting fails, the page SHALL NOT triage. Answering SHALL NOT itself change the label or verdict.

#### Scenario: Pick and submit
- **WHEN** the person opens a needs-info issue with two questions, changes one pick and submits
- **THEN** one comment is posted with both questions and the chosen answers

#### Scenario: Open question
- **WHEN** a question has no options
- **THEN** Submit stays disabled until text is typed in its box

#### Scenario: Questions have changed
- **WHEN** answers are posted whose count differs from the latest verdict's questions
- **THEN** the route refuses and nothing is posted

#### Scenario: Triaged again after answering
- **WHEN** the person submits answers to #12 and the answers are posted
- **THEN** the page posts to `/api/issues/12/triage`, the reader shows that triage is running with no question form, and when it ends the reader shows the new verdict's questions, or none if the issue is no longer in needs info

#### Scenario: Answers fail to post
- **WHEN** posting the answers fails
- **THEN** the page does not triage, shows the error, and the form stays
