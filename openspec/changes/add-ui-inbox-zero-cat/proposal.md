## Why

At inbox zero the floor is empty. The prototype rewards that with a sleeping cat; this change ports it. The feature inventory (`docs/ui-kickoff/design/feature-inventory.md`, E1) lists it last and optional.

## What Changes

- When nothing runs and nothing is queued for 1.5 s, the floor's particles form a sleeping rainbow cat in the Catppuccin accents, breathing, with a `z` drifting up now and then. It leaves when work arrives.
- `z z z` within 1.2 s on the Agents view, or a triple-click on empty floor, summons the cat on a busy floor and dismisses a cat summoned that way. Clicking the cat pets it: a pink heart (at most three) and a short purr. Hovering twitches an ear.
- Under reduced motion the cat forms at once, with no breath, purr or `z`.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the cat.

## Impact

- `ui/src/components/Cat.ts`: the shape and the drawing, ported from the prototype's `catShape`, `drawCat` and `petCat`.
- `ui/src/components/Floor.tsx`: the cat drawn after the deck, the click and hover plumbing, the `--cat-*` tokens read with the others.
- `ui/src/App.tsx`: the `z` key.

## Design references

`docs/design/README.md`: Easter egg (not documented in the UI), Tokens (`--cat-*`), Motion (reduced motion). Inventory: E1.

## Fidelity

Matches the prototype: the shape, the colours cycling through the seven accents with pink for the nose and cheeks, the forming, sleeping and leaving states and their timings, the hearts, the purr, the ear twitch, the `z`. Adapted: nothing. Compare against: the cat sleeping on an empty floor, after a pet, Latte and Mocha.

## Simplicity

Left out: any mention of it in the UI.
