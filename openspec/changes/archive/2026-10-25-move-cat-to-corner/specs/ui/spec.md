## ADDED Requirements

### Requirement: Where the cat sleeps

The hidden cat SHALL form, sleep and leave at the back right corner of the Agents floor, not at the centre, and SHALL be drawn smaller than it was at the centre. The cat SHALL stay inside the floor's outline on the canvas, with its hearts and snore on the canvas, and running changes SHALL keep clear of it while it sleeps. Clicking the cat SHALL pet it, and hovering it SHALL make it twitch, at that position. Under reduced motion the cat SHALL still form at once and SHALL NOT breathe, purr or snore.

#### Scenario: Summoned on an empty floor
- **WHEN** the cat is summoned
- **THEN** it forms and sleeps at the back right corner, not at the centre

#### Scenario: Many running changes
- **WHEN** the cat is summoned while many changes run
- **THEN** the running rows close up in front of the cat and do not cover it

#### Scenario: Pet at the corner
- **WHEN** the person clicks the cat at the corner
- **THEN** a heart shows and the cat purrs

#### Scenario: Clicking the centre
- **WHEN** the person clicks where the cat used to sleep
- **THEN** nothing is petted

#### Scenario: Dismissed
- **WHEN** the cat is dismissed
- **THEN** its particles fade at the corner
