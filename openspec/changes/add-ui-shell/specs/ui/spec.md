## ADDED Requirements

### Requirement: The page is built in

The page's source SHALL live under `ui/` and its build output under `ui/dist/`, which is not committed. Building `fx` SHALL build the page, so building or installing from source needs Node.js. `fx ui` SHALL serve that build. The page SHALL load no fonts, scripts or styles from the network.

#### Scenario: Build from a clean clone
- **WHEN** a person runs `cargo build` in a clean clone with Node.js installed
- **THEN** the build installs the page's dependencies, builds the page, and `fx ui` serves it

### Requirement: Theme

The page SHALL follow the system's light or dark preference by default, using the Latte tokens for light and Mocha for dark, and SHALL offer a toggle between the two, and the browser SHALL remember the choice.

#### Scenario: Dark system, toggled to light
- **WHEN** the system prefers dark and the person toggles the theme
- **THEN** the page shows Latte, and shows Latte again after a reload

### Requirement: Header and views

The page SHALL show a header with the repository's `owner/name`, a segmented switch between the Issues and Agents views, and the theme toggle. The views SHALL switch with the scene transition: 480ms, the same motion reversed on the way back, and no motion when the system asks for reduced motion.

#### Scenario: Switch views
- **WHEN** the person presses Agents
- **THEN** the Agents view is shown and the switch marks it as pressed

### Requirement: Keymap

`1` SHALL show Issues, `2` SHALL show Agents, and `Esc` SHALL close the topmost layer when one is open. Shortcuts SHALL NOT fire while the person types in a field, nor with a modifier key held.

#### Scenario: Typing
- **WHEN** the person types `2` in a text field
- **THEN** the view does not change

### Requirement: The project route

`GET /api/project` SHALL return the repository as `{ "repo": "owner/name" }`.

#### Scenario: Read the project
- **WHEN** the page requests `/api/project` with the token
- **THEN** the response is `200` JSON holding the repository name
