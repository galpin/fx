## ADDED Requirements

### Requirement: The Explore reply box takes several lines

The Explore chat's reply box SHALL accept line breaks, keep the line breaks of pasted text, grow with its content up to a limit and scroll beyond it. Enter SHALL send the reply, Shift+Enter SHALL insert a line break without sending, and Enter during IME composition SHALL NOT send. The box SHALL keep the accessible name "Reply". A sent message SHALL show its line breaks in the chat log.

#### Scenario: Shift+Enter
- **WHEN** a person types text in the reply box and presses Shift+Enter
- **THEN** a line break is inserted and nothing is sent

#### Scenario: Enter sends
- **WHEN** a person types "Add a test" in the reply box and presses Enter
- **THEN** the reply is sent and, once it succeeds, the box is cleared

#### Scenario: Composing
- **WHEN** a person presses Enter to confirm an IME composition
- **THEN** nothing is sent

#### Scenario: Pasted lines
- **WHEN** a person pastes three lines into the reply box
- **THEN** the box holds all three lines, and the sent message shows them on three lines in the chat log

#### Scenario: A failed send
- **WHEN** sending fails
- **THEN** the box keeps its text, line breaks included
