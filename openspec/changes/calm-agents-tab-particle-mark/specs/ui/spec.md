## MODIFIED Requirements

### Requirement: The Agents tab shows agent activity as particles

After the word Agents, the tab SHALL hold a 20px canvas in place of a count. It SHALL draw one particle per running change, a change an agent works on or one that needs you, and at least 3, repeating the changes' kinds. A working change's particle SHALL be `--working` and a needs-you change's `--signal`, read from the tokens, and the canvas SHALL redraw when the theme changes. While any agent works, the beat SHALL be 4.8s, with or without a change that needs you. In each beat the particles SHALL spiral in from a ring of about 5px over the first 45%, hold gathered until 62%, then spiral out with a gentle swirl; needs-you particles SHALL use a tighter lane at 0.75 of that radius. The cluster SHALL NOT turn while it holds, and each particle SHALL draw a short fading tail of about 3 earlier positions. When no agent works and a change needs you, the particles SHALL rest gathered with no swirl, spin or tails, and the needs-you particles SHALL pulse in `--signal` every 2.2s, independent of the beat. With no running changes the canvas SHALL NOT show. Under `prefers-reduced-motion` the particles SHALL rest gathered with no tails and no animation SHALL run. Drawing SHALL stop while the page is hidden. The tab SHALL have an aria-label saying how many changes need you and how many agents are working.

#### Scenario: Agents only working
- **WHEN** two changes are driven and none needs the person
- **THEN** three Teal particles move on a 4.8s beat, with short tails and no spin while they hold

#### Scenario: A change needs you
- **WHEN** one change is working and one needs the person
- **THEN** the mark has a Teal and an orange particle among at least 3, on a 4.8s beat

#### Scenario: Only needs-you changes
- **WHEN** no change is working and one needs the person
- **THEN** the particles rest gathered with no swirl, spin or tails, and the orange particles pulse every 2.2s

#### Scenario: Nothing running
- **WHEN** no change is working or needs the person
- **THEN** the tab shows only the word Agents

#### Scenario: Reduced motion
- **WHEN** the person prefers reduced motion
- **THEN** the particles rest gathered, with no tails, and nothing animates
