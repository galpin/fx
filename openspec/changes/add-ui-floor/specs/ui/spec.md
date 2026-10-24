## ADDED Requirements

### Requirement: The floor

The Agents view SHALL draw every live change as a swarm on a floor with one lane per stage, in order: Shape, Build, Check, Review, Merge. A swarm SHALL sit in the lane of its change's next step, with a trail from the left edge to its position and a tick at each lane it has passed. A change that needs the person SHALL sit in the front row, with the signal colour for its swarm, trail and a slow pulse; every other swarm SHALL use the foreground colour and SHALL NOT loop. Up to five swarms, each SHALL show its title. Above five, each SHALL show only its number, and its title on hover, on selection and when it needs the person.

#### Scenario: One needs you
- **WHEN** #12 waits at a question and #15 is building
- **THEN** #12's swarm is in the Build lane's front row in the signal colour with a pulse, and #15's swarm is in the Build lane behind it in the foreground colour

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

The canvas SHALL be hidden from assistive technology; the Running list SHALL carry the same changes and states. A swarm whose change is stopped or has failed SHALL keep turning, slower and fainter than a driven one. Under reduced motion, swarms SHALL NOT move and state changes SHALL apply at once. Clicking a swarm SHALL select its change; clicking empty floor SHALL clear the selection.

#### Scenario: A stopped change
- **WHEN** a change is stopped or has failed
- **THEN** its swarm keeps turning, slower and fainter than a driven one

#### Scenario: Reduced motion
- **WHEN** the system asks for reduced motion
- **THEN** particles sit at their positions and no pulse plays
