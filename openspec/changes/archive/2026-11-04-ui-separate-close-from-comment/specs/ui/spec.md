## ADDED Requirements

### Requirement: Close is set apart from the comment form

The issue reader SHALL draw a horizontal separator across the section between the comment form and the Close button, in the theme's border colour. It SHALL show only when Close shows.

#### Scenario: Close shows
- **WHEN** a person reads an open issue with no live change
- **THEN** a separator divides the comment form from Close

#### Scenario: Close hidden
- **WHEN** a person reads an issue with a live change
- **THEN** no separator shows below the comment form
