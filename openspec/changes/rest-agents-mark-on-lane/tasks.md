## 1. Resting position

- [ ] 1.1 In `ui/src/components/Comet.tsx`, add a pure `rest(i, count)` returning the lane radius (`RING * LANE`) and an angle of `-PI/2 + 2*PI*i/count`; test it in `Comet.test.ts` (first at the top, even spacing, radius 3.75).
- [ ] 1.2 In `paint`, draw the calm branch (and reduced motion when calm) at `rest`, with dot radius 1.4, no tails and no `at(IN, …)`; keep the working branch as is. Alpha stays `pulse(time)` when calm and not reduced, 1 under reduced motion.
- [ ] 1.3 Under reduced motion the particles rest on the lane at full opacity when calm, and gathered as now otherwise.

## 2. Docs and story

- [ ] 2.1 Update the Floating groups line in `docs/design/README.md` (calm and reduced-motion clauses).
- [ ] 2.2 Update the `CometNeedsYou` caption in `ui/src/stories/Panels.stories.tsx`.
- [ ] 2.3 Run `openspec validate rest-agents-mark-on-lane --strict` and the ui tests.
