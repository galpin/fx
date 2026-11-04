## MODIFIED Requirements

### Requirement: Floating controls replace the header

The page SHALL have no header row. The mark and the Issues/Agents switch, with the activity mark on Agents, SHALL float 16px from the top left of both views, followed by a + button that opens the command bar. The page's tools (Terminal, Activity and the theme) SHALL live in the project menu on the mark, not in a group of their own. Each group SHALL be 32px tall with 26px buttons, a `--card` fill, an `--input` border, radius 8 and the small shadow; the selected option inside a group SHALL be `--muted` with an `--input` inset outline. The content of each view SHALL start 64px from the top, so that nothing sits under the groups.

#### Scenario: Both views
- **WHEN** the person switches between Issues and Agents
- **THEN** the mark and switch stay in place; the Backlog heading and the floor's Running card start 64px from the top, under them, and the reader's title and the Running heading start 16px from the top

## ADDED Requirements

### Requirement: The Agents tab shows agent activity as particles

After the word Agents, the tab SHALL hold a 20px canvas in place of a count. It SHALL draw one particle per running change, a change an agent works on or one that needs you, and at least 3, repeating the changes' kinds. A working change's particle SHALL be `--working` and a needs-you change's `--signal`, read from the tokens, and the canvas SHALL redraw when the theme changes. The beat SHALL be 4.8s while agents only work and 2.4s once any change needs you. In each beat the particles SHALL spiral in from a ring of about 6.5px over the first 45%, hold gathered until 62%, then spiral out; needs-you particles SHALL use a tighter, quicker lane at 0.75 of that radius. The cluster SHALL turn slowly throughout, and each particle SHALL draw a fading tail of about 7 earlier positions. With no running changes the canvas SHALL NOT show. Under `prefers-reduced-motion` the particles SHALL rest gathered with no tails and no animation SHALL run. Drawing SHALL stop while the page is hidden. The tab SHALL have an aria-label saying how many changes need you and how many agents are working.

#### Scenario: Agents only working
- **WHEN** two changes are driven and none needs the person
- **THEN** three Teal particles move on a 4.8s beat

#### Scenario: A change needs you
- **WHEN** one change is working and one needs the person
- **THEN** the mark has a Teal and an orange particle among at least 3, on a 2.4s beat

#### Scenario: Nothing running
- **WHEN** no change is working or needs the person
- **THEN** the tab shows only the word Agents

#### Scenario: Reduced motion
- **WHEN** the person prefers reduced motion
- **THEN** the particles rest gathered, with no tails, and nothing animates
