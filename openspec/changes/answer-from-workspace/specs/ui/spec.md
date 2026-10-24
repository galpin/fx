## ADDED Requirements

### Requirement: Answering and resuming in the workspace

When the change is not being driven and waits at the lead's question, the workspace SHALL show the question's options with the recommended one marked and a box to answer in the person's own words, as the agent panel does. Choosing an option or sending the typed answer SHALL record the answer and the server SHALL drive the change on. When the change is not being driven, has no stop and has not failed, the workspace header SHALL show a Resume action that resumes it, as the agent panel does.

#### Scenario: Choosing an option
- **WHEN** #12 waits at a question with two options and the person opens the workspace and chooses the recommended one
- **THEN** the page posts `answer` with that option for #12 and the change carries on

#### Scenario: Answering in own words
- **WHEN** the person types an answer in the workspace's box and sends it
- **THEN** the page posts `answer` with the typed text

#### Scenario: A stopped run
- **WHEN** #12 stopped with no question and has not failed
- **THEN** the workspace header shows Resume, and choosing it resumes #12

#### Scenario: Nothing to answer
- **WHEN** the change is driven, or has failed
- **THEN** the workspace shows no answer form and no Resume
