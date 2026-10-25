## 1. Move the cat

- [x] 1.1 `Cat.ts`, `Floor.tsx`: `drawCat` takes the anchor from `Floor.tsx` at the back right corner, draws at 0.7 of the current scale, and leaves in place. `underCat` and the hover check follow the anchor. While the cat is summoned, the running rows stop short of it.
- [x] 1.2 `Cat.test.ts`: the cat's `catAt` is at the anchor, the centre is not a hit, and its extent and hearts stay within the real projected floor in both camera presets. Keep the form, sleep and leave test and the reduced motion case passing.

## 2. Checks

- [x] 2.1 `just ui-test`, `just design-check` and `openspec validate move-cat-to-corner --strict` pass.
- [x] 2.2 `Floor.test.ts`: with many running changes and the cat summoned, no row passes the cat. Anchor and clearance were tuned against the real projection in `Cat.test.ts`.
