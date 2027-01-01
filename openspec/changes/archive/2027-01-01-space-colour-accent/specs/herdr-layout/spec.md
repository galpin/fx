## ADDED Requirements

### Requirement: The title bar carries the space's colour

The `fx` layout's title bar SHALL have a 2 pixel line along its whole bottom edge in the shown space's colour, the same colour as the square and name beside the space's name, in fx spaces and plain spaces. The title bar's background, text and buttons SHALL not change colour.

#### Scenario: Switching spaces
- **WHEN** the person selects a space whose colour differs from the one shown
- **THEN** the line along the title bar's bottom edge takes the newly selected space's colour

#### Scenario: Changing the space's colour
- **WHEN** the person changes the shown space's colour in the sidebar
- **THEN** the line takes the new colour without a restart
