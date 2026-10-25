## 1. Move the cat

- [x] 1.1 `Cat.ts`, `Floor.tsx`: `drawCat` takes the anchor from `Floor.tsx` at the back right corner, draws at 0.7 of the current scale, and leaves in place. `underCat` and the hover check follow the anchor.
- [x] 1.2 `Cat.test.ts`: the cat's `catAt` is at the anchor, the centre is not a hit, and its extent and hearts stay within the projected floor. Keep the form, sleep and leave test and the reduced motion case passing.

## 2. Checks

- [x] 2.1 `just ui-test`, `just design-check` and `openspec validate move-cat-to-corner --strict` pass.
- [ ] 2.2 In `just ui-gallery`, summon the cat with no, few and many running changes in Latte and Mocha. It stays whole, and the forming particles read well.
