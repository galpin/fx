## MODIFIED Requirements

### Requirement: The title bar shows the person's own tabs

In a space that uses fx, the title bar SHALL show a chip for the space's first tab, named as Herdr names it, then a chip for each tab that runs no fx agent. The chip of the active tab SHALL show as selected. Clicking a chip SHALL show that tab.

#### Scenario: A tab of your own
- **WHEN** the person makes a new tab in a space that uses fx
- **THEN** its chip shows just after the first tab's chip in the title bar

#### Scenario: The first tab's name
- **WHEN** the person renames the space's first tab to "main"
- **THEN** the title bar's first chip says "main"

#### Scenario: Selecting the first tab
- **WHEN** a tab of the person's own is shown and the person clicks the first tab's chip
- **THEN** the first tab is shown and its chip is selected
