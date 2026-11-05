## ADDED Requirements

### Requirement: The Backlog keeps every open issue

The Issues view's Backlog list SHALL hold every open issue, queued and running ones included, in the order the issues route returns them, and its header SHALL show how many issues are open. A queued issue's row SHALL show "queued N" in muted text, where N is its place in the queue. A row whose issue has a live change SHALL show the Running list's dot and stage: the Teal working dot and the stage while an agent works, the signal dot and "needs you" when the change needs the person. The Running and Queue lists SHALL be unchanged.

#### Scenario: A queued issue stays
- **WHEN** #21 is the second queued issue
- **THEN** #21 stays in the Backlog in its usual position and its row reads "queued 2" in muted text

#### Scenario: A running issue stays
- **WHEN** #15 is being built
- **THEN** #15 stays in the Backlog and its row shows the Teal working dot and "building"

#### Scenario: A running issue needs you
- **WHEN** the change for #18 needs the person
- **THEN** #18's row shows the signal dot and "needs you"

#### Scenario: The count
- **WHEN** four issues are open, one queued and one running
- **THEN** the Backlog header reads "4 open"
