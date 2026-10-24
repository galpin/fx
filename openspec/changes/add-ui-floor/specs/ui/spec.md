## ADDED Requirements

### Requirement: The floor

The Agents view SHALL draw every live change as a swarm on a floor with one lane per stage, in order: Shape, Build, Check, Review, Merge. A swarm SHALL sit in the lane of its change's next step, with a trail from the left edge to its position and a tick at each lane it has passed. A change that needs the person SHALL sit in the front band, with the signal colour for its swarm and trail and a slow pulse. Each such change SHALL have its own row, and the band SHALL grow deep enough to hold them all. Of the rest, a swarm an agent is working on SHALL use the working colour, every other swarm the foreground colour, and none SHALL pulse. Once issues and runs have loaded and nothing is running or queued, the floor SHALL ask the person to queue an issue and offer a button to the Issues view. The prompt and button SHALL fade in after the last swarm has left. Up to five swarms, each SHALL show its title. Above five, each SHALL show only its number, and its title on hover, on selection and when it needs the person.

#### Scenario: Two need you in one lane
- **WHEN** #30 and #31 are both ready for review
- **THEN** both swarms are in the Merge lane's front band, each in its own row

#### Scenario: One needs you
- **WHEN** #12 waits at a question and #15 is building
- **THEN** #12's swarm is in the Build lane's front band in the signal colour with a pulse, and #15's swarm is in the Build lane behind it in the working colour

#### Scenario: An empty floor
- **WHEN** nothing runs and nothing is queued
- **THEN** the floor says to queue an issue and offers Go to Issues

### Requirement: The view toggle

The Agents view SHALL offer angled and overhead views, and SHALL default to overhead once more than twelve swarms show.

#### Scenario: Overhead
- **WHEN** the person presses the overhead button
- **THEN** the camera pitches to the overhead preset and the button is marked pressed (`aria-pressed`)

### Requirement: The queue card

The next queued issue SHALL show as a card by the floor's deck. When a queued issue's change starts, its card SHALL fly to the Shape lane and become a swarm. When a change merges or is dropped, its swarm SHALL leave to the right.

#### Scenario: A change starts
- **WHEN** #21 is first in the queue and its change starts
- **THEN** the card flies onto the floor and #21's swarm appears in the Shape lane

### Requirement: Accessible and calm

The canvas SHALL be hidden from assistive technology; the Running list SHALL carry the same changes and states. A swarm whose change an agent is working on SHALL show in the working colour and turn faster than any other swarm. A swarm whose change is stopped or has failed SHALL keep turning, slower and fainter than a driven one. Under reduced motion, swarms SHALL NOT move and state changes SHALL apply at once. Clicking a swarm SHALL select its change; clicking empty floor SHALL clear the selection.

#### Scenario: A change being built
- **WHEN** an agent is working on a change
- **THEN** its swarm and trail show in the working colour and turn faster than any other swarm

#### Scenario: A stopped change
- **WHEN** a change is stopped or has failed
- **THEN** its swarm keeps turning, slower and fainter than a driven one

#### Scenario: Reduced motion
- **WHEN** the system asks for reduced motion
- **THEN** particles sit at their positions and no pulse plays
