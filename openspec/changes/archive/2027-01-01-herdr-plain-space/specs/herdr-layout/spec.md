## ADDED Requirements

### Requirement: A space can turn fx off

The `fx` layout's title bar SHALL have a panel button, shown bright in a space that uses fx and dim in a plain space. Clicking it SHALL turn fx off for the shown space only, and clicking it again SHALL turn fx back on. The choice SHALL be kept per space across restarts of herdr. A space SHALL use fx until the person turns it off.

#### Scenario: Turning fx off
- **WHEN** the person clicks the panel button in a space that uses fx
- **THEN** that space becomes plain and every other space keeps fx

#### Scenario: Turning fx back on
- **WHEN** the person clicks the panel button in a plain space
- **THEN** the space shows Mission Control and the right-hand panel again

#### Scenario: After a restart
- **WHEN** the person turned fx off in a space and restarts herdr
- **THEN** the space is still plain

### Requirement: A plain space is an ordinary Herdr space

In a plain space, the layout SHALL hide the right-hand panel and show the selected tab across the whole width. The title bar SHALL show the space's name, the new-tab button and the panel button, and no Mission Control title or zoom button. The title bar SHALL also show a chip for each of the space's tabs, after the space's name. Selecting any tab, including one that runs an fx agent, SHALL show it. The tab keys SHALL show the previous and next tab, and the zoom key SHALL do nothing. The mod SHALL not read costs or run `fx issues --json` for a plain space.

#### Scenario: Selecting a plain space
- **WHEN** the person selects a plain space
- **THEN** the right-hand panel is hidden and its selected tab fills the work area

#### Scenario: Selecting an fx space after a plain one
- **WHEN** the person selects a space that uses fx after a plain one
- **THEN** that space's Mission Control and right-hand panel are shown as before

#### Scenario: An agent's tab in a plain space
- **WHEN** the person selects a tab running an fx agent in a plain space
- **THEN** that tab is shown and the keyboard goes to it

#### Scenario: Tab keys in a plain space
- **WHEN** the person presses ⇧⌘] in a plain space
- **THEN** the next tab is shown

### Requirement: The title bar shows the person's own tabs

In a space that uses fx, the title bar SHALL show a chip for each tab that runs no fx agent, just after "Mission Control". Clicking a chip SHALL show that tab.

#### Scenario: A tab of your own
- **WHEN** the person makes a new tab in a space that uses fx
- **THEN** its chip shows just after "Mission Control" in the title bar
