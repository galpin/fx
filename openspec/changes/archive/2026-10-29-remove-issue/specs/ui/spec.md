## ADDED Requirements

### Requirement: Remove an issue from the reader

The issue reader SHALL offer Remove on an open issue that has no live change. Remove SHALL ask for confirmation in place, then close the issue on GitHub as not planned through `DELETE /api/issues/{n}`, and the issue SHALL leave the open list. For an issue with a live change the route SHALL close nothing and answer with an error that says to run `fx drop {n}` first, and the page SHALL show that error.

#### Scenario: Confirmed
- **WHEN** a person chooses Remove on #7 and confirms
- **THEN** #7 is closed as not planned and is no longer in the open list

#### Scenario: Live change
- **WHEN** the route is called for an issue with a live change
- **THEN** the issue stays open and the error names `fx drop`
