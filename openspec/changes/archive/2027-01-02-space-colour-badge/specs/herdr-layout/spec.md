## MODIFIED Requirements

### Requirement: The title bar carries the space's colour

The `fx` layout's title bar SHALL show the shown space's square and name together in a rounded badge, in fx spaces and plain spaces. The badge's background SHALL be the space's colour at 38% opacity over the title bar's background, the square SHALL be in the space's colour, and the name SHALL be in the normal foreground colour. The title bar SHALL have no line in the space's colour along its bottom edge, and its background and buttons SHALL not change colour.

#### Scenario: Switching spaces
- **WHEN** the person selects a space whose colour differs from the one shown
- **THEN** the badge's tint and square take the newly selected space's colour

#### Scenario: Changing the space's colour
- **WHEN** the person changes the shown space's colour in the sidebar
- **THEN** the badge's tint and square take the new colour without a restart
