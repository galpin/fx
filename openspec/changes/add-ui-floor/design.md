## Context

See proposal.md. The prototype's floor is a frame loop over a simulation of fake agents (`stepSim`), a camera (`geo`, `proj`), and drawing routines that read theme colours as RGB triples. The page already has the runs (number, lane, stop, driven) and the queue, refetched on events.

## Goals / Non-Goals

**Goals:** the prototype's drawing, on the page's data, with the simulation reduced to what real changes have: a lane, whether it needs the person, whether it is driven, and its arrival and departure.

**Non-Goals:** per-file heat, progress within a lane, chat, the cat.

## Decisions

- **One component, one frame loop.** `Floor.tsx` keeps the swarms in a ref (number, lane, needs you, position, particles) and runs `requestAnimationFrame` while mounted. Each render syncs the props (runs, queue, titles, selection, overhead) into the ref: new runs become swarms (through the card flight when they came from the queue), gone runs start leaving, lane and state update in place. React never renders a frame.
- **Colours from the tokens.** When the theme class changes, the frame loop reads `--foreground`, `--signal`, `--card`, `--background` and `--muted-foreground` with `getComputedStyle(document.documentElement)` and parses them to RGB. The canvas needs colour strings with alpha, so one helper builds them; that line carries a `design-ok` note, since the check cannot see the values come from tokens.
- **Geometry generalised by lane count.** Half-width is the lane count (lanes are two units wide), the fit margin is the half-width plus 1.1, the deck sits 0.85 units left of the floor's edge; everything else keeps the prototype's numbers.
- **Progress** is a fixed third of the lane, since the log gives no progress inside a step. A driven swarm's particles orbit slowly; a stopped one sits still.
- **The card flight** starts when a run appears whose number was in the queue at the previous sync; otherwise the swarm spawns in place with the burst.
- **Reduced motion.** Read once from `matchMedia`. Particles snap to their targets, the pulse and burst do not play, and the camera jumps to its preset.
- **Hit testing** reuses the prototype's distance test on the projected centre; a click selects or clears through the page's `picked` state, the same selection the Running list uses.

## Risks / Trade-offs

- [A frame loop runs while the Agents view is hidden] → the loop pauses when the view is not `agents`, through a prop.
- [Reading computed styles each sync] → a few string reads per render; fine.
