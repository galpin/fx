## ADDED Requirements

### Requirement: A failed change can be resumed with notes

A change that failed SHALL stay on the floor, not driven, until it is resumed or dropped. Resuming SHALL need notes and SHALL be recorded as `resumed { notes }`. A change that failed after approval SHALL go to the lead with the notes as its trouble and a fresh trouble budget. A change whose proposal failed to validate SHALL go back to propose with the notes. Resuming SHALL move the issue's label from `fx: failed` to `fx: building` or `fx: proposing`. A dropped or merged change SHALL NOT be resumed.

#### Scenario: The lead gave up
- **WHEN** a change failed on `give_up` and the person resumes it with notes
- **THEN** the lead runs next with the notes as its trouble and `limits.lead_steps` steps, and #N is labelled `fx: building`

#### Scenario: The proposal did not validate
- **WHEN** a change failed on an invalid proposal and the person resumes it with notes
- **THEN** the proposer runs again with the notes and #N is labelled `fx: proposing`

#### Scenario: A failed change is not started
- **WHEN** the server fills the floor and #N's change has failed
- **THEN** it stays live and is not started

### Requirement: fx go asks about a failed change

`fx go <n>` on a failed change with a terminal SHALL show the reason it failed and ask `[r]esume with notes / [o]pen / [d]rop / [l]ater`. Resume SHALL ask for the notes. Without a terminal it SHALL stop and exit `1` as before.

#### Scenario: Resume at the prompt
- **WHEN** a person runs `fx go 12` on a failed change and chooses resume
- **THEN** fx asks for notes, logs `resumed` and carries the change on

#### Scenario: No terminal
- **WHEN** `fx go 12` runs on a failed change without a terminal
- **THEN** fx reports the failure and exits `1`
