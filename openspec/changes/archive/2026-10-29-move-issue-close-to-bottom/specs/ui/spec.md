## MODIFIED Requirements

### Requirement: Remove an issue from the reader

The issue reader SHALL offer Close at the bottom of the reader, after the description and comments, on an open issue that has no live change; the header SHALL NOT offer it. Close SHALL open a modal dialog that says the issue closes on GitHub as not planned, with Cancel and Close actions, and that blocks the page behind it. Cancel, Esc and a click outside the dialog SHALL close the dialog and leave the issue open. Confirming SHALL close the issue on GitHub as not planned through `DELETE /api/issues/{n}`, and the issue SHALL leave the open list. For an issue with a live change the route SHALL close nothing and answer with an error that says to run `fx drop {n}` first, and the page SHALL show that error.

#### Scenario: Confirmed
- **WHEN** a person chooses Close at the bottom of #7 and confirms in the dialog
- **THEN** #7 is closed as not planned and is no longer in the open list

#### Scenario: Cancelled
- **WHEN** a person chooses Close on #7 and then presses Esc or chooses Cancel
- **THEN** the dialog closes and #7 stays open

#### Scenario: Live change
- **WHEN** the route is called for an issue with a live change
- **THEN** the issue stays open and the error names `fx drop`
