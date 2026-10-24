## ADDED Requirements

### Requirement: Answering and resuming in the workspace

When the change is not being driven and waits at the lead's question, its main action SHALL be Answer, in the agent panel and in the workspace header. The workspace SHALL show a Question tab before Spec, Changes and Terminal, marked with the signal dot, and SHALL select it when the workspace opens at a question or a question arrives while it is open. The tab SHALL show the question, the options with the recommended one chosen and marked, a box to answer in the person's own words, and one Answer button that records the typed text if there is any and the chosen option otherwise; the server SHALL then drive the change on. In the workspace, Answer in the header SHALL select the Question tab and SHALL not show while that tab is selected. In the agent panel, Answer SHALL open the workspace. When the change no longer waits at a question, the Question tab SHALL go away and a selected Question tab SHALL give way to Spec. When the change is not being driven, has no stop and has not failed, the workspace header SHALL show a Resume action that resumes it, as the agent panel does.

#### Scenario: Opening at a question
- **WHEN** #12 waits at a question with two options and the person opens its workspace
- **THEN** the tabs are Question, Spec, Changes and Terminal, Question is selected, and it shows the question with the recommended option chosen

#### Scenario: Choosing an option
- **WHEN** the person chooses an option on the Question tab and selects Answer
- **THEN** the page posts `answer` with that option for #12 and the change carries on

#### Scenario: Answering in own words
- **WHEN** the person types an answer on the Question tab
- **THEN** no option stays chosen, and Answer posts `answer` with the typed text

#### Scenario: Answer from the agent panel
- **WHEN** #12 waits at a question and the person selects Answer in its agent panel
- **THEN** the workspace opens on the Question tab and nothing is posted

#### Scenario: Back to the question
- **WHEN** the person moves to the Spec tab and selects Answer in the workspace header
- **THEN** the Question tab is selected again

#### Scenario: The question is answered
- **WHEN** #12 stops waiting at the question while its workspace is open
- **THEN** the Question tab goes away and Spec is selected

#### Scenario: A stopped run
- **WHEN** #12 stopped with no question and has not failed
- **THEN** the workspace header shows Resume, and choosing it resumes #12

#### Scenario: Nothing to answer
- **WHEN** the change is driven, or has failed
- **THEN** the workspace shows no Question tab and no Resume
