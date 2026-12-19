## ADDED Requirements

### Requirement: The person holds the review in words

The change agent SHALL stop asking for reviews when the person tells it in words to hold the review, such as "hold the review". While held, it SHALL keep committing and pushing its work, and SHALL NOT run `fx:review`. fx SHALL offer no command that holds or resumes a review.

#### Scenario: Iterating while held
- **WHEN** the person has told the change agent to hold the review, and then asks it for a change
- **THEN** the agent makes the change, commits and pushes it, and doesn't ask for a review

### Requirement: A review running when the hold starts is left alone

A review already running when the person holds the review SHALL finish and post its verdict. While held, the change agent SHALL NOT act on that verdict, whether clean or with findings, and SHALL NOT ask for another review.

#### Scenario: Verdict arrives while held
- **WHEN** a review posts its verdict while the review is held
- **THEN** the change agent neither fixes its findings nor asks for a review, and tells the person a verdict is waiting for when they resume

### Requirement: The person resumes the review in words

When the person tells the change agent in words to review, such as "review it now", the hold SHALL end and the agent SHALL ask for a review of its current commit, then follow its review loop as before.

#### Scenario: Resuming
- **WHEN** the review is held, the agent has pushed commits since the last review, and the person says "review it now"
- **THEN** the agent asks for a review of its current commit

### Requirement: A hold doesn't skip the review

A held review SHALL only defer the review: `fx:merge` SHALL still need a clean fx review of the head commit, and reviews asked for before or after a hold SHALL count towards the third review with findings as before.

#### Scenario: Merging while held
- **WHEN** the review is held and the head commit has no clean fx review
- **THEN** `fx:merge` refuses, as it does for any change without one
