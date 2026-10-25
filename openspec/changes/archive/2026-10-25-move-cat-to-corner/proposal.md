## Why

The hidden sleeping cat forms in the middle of the Agents floor, where it sits among the active changes and looks out of place.

## What Changes

- The cat forms, sleeps and leaves at the back right corner of the floor, at a smaller size, instead of the centre.
- Petting, the heart, the purr, the hover twitch, reduced motion and the way the cat is summoned and dismissed stay as they are.
- When dismissed, the cat's particles fade where it sleeps, instead of flying to the left edge.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: adds where the hidden cat sleeps. The requirement for the cat itself is in the unarchived `add-ui-inbox-zero-cat` change and is not edited here.

## Impact

- `ui/src/components/Cat.ts`: the cat's anchor, scale and exit target.
- `ui/src/components/Floor.tsx`: passes the anchor to `drawCat`.
- `ui/src/components/Cat.test.ts`: the position and bounds.
