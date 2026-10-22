## Why

The Agents view is the reason the UI exists. One glance shows what runs, where each change stands, and which ones need you. The prototype's floor does that with lanes and swarms; this change rebuilds it on real changes.

## What Changes

- The floor: a 2D canvas with the prototype's projection and camera, one lane per stage (Shape, Build, Check, Review, Merge, from the change's next step), a swarm of particles per live change at its lane, progress trails behind each swarm. The needs-you row sits at the front with the signal band, and a swarm that needs you pulses slowly. The label rule: titles up to five swarms, numbers above that, and the title on hover, on selection and on needs you.
- The angled/overhead toggle at the bottom left; overhead by default past twelve swarms.
- The queue card on the floor: the next queued issue as a card by the deck; when a queued issue's change starts, the card flies in and becomes a swarm. A swarm leaves to the right when its change merges or is dropped.
- Clicking a swarm selects it (the panel highlights it; the agent panel comes next). Clicking empty floor clears the selection.
- The canvas is `aria-hidden`; the Running list carries the same changes and states for assistive technology. Under reduced motion nothing moves: swarms sit still and state changes instantly.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the Agents view's floor.

## Impact

- `ui/src/components/Floor.tsx`: the canvas, ported from the prototype's `geo`, `proj`, `drawFloor`, `drawTrails`, `drawAgent`, `drawCard`, `drawDeck`, `stepSim`, `hit`.
- `ui/src/App.tsx`: the Agents layer holds the floor and the toggle; runs and the queue feed it.
- No server change.

## Design references

`docs/design/README.md`: Principles, Colour rules (signal for needs you only), Motion (only needs you loops, 2.2s), Layout reference (Agents view), Behaviour at scale, Glossary (Agents, never "Floor" in the UI). Inventory: A1, A2, A3, A4, A5, A6, A7.

## Fidelity

Matches the prototype: the projection, camera presets and fit, the lane fills and grid, the needs-you band and its labels, trail gradients and lane ticks, swarm particle counts, orbit radii and the pulse, the label rule and sizes, the deck label and card, the card's flight path and the spawn burst, the leave animation, the hit radius, the toggle's icons and placement. Adapted: five lanes instead of four, so the floor is ten units wide and the fit widens with it. The log gives no progress inside a lane, so every swarm sits a third of the way into its lane. The swarm states come from the change's stop (an approval, a checkpoint and a question all read as needs you). A stopped change shows its swarm still with no trail tick ahead. The back row reads "Running", the glossary's word, where the prototype said "Working". Compare against: the Agents view with three swarms (one needing you), with seven swarms (numbers only), the card fly-in, angled and overhead, Latte and Mocha.

## Simplicity

Left out: the cat (its own change), "lively" motion, camera drag and zoom, signal colour options, a lane for triage, file heat (the prototype's per-file activity), and chat bubbles.
