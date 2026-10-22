## Context

See proposal.md. The floor already runs a frame loop with the tokens parsed to RGB and knows when nothing is live or queued.

## Goals / Non-Goals

**Goals:** the prototype's cat, as it is.

**Non-Goals:** anything new.

## Decisions

- **Its own file.** `Cat.ts` holds the shape and the drawing, with the state it needs on the floor's state object, so `Floor.tsx` stays under its size limit and the cat can go without touching the floor.
- **The accents from the tokens**, `--cat-red` through `--cat-mauve` and `--cat-pink`, read with the other colours.
- **Idle means** no swarm that is not leaving, an empty queue and no card in flight, for a second and a half, as the prototype counts it.

## Risks / Trade-offs

- [A frame loop with the cat on an idle page] → the loop already runs while the Agents view shows; the cat adds a few hundred strokes.
