## 1. Mark

- [ ] 1.1 `ui/src/components/Floor.tsx`: export `hex`. `ui/src/components/Comet.tsx`: the pure `at(phase, kind)` and particle list, with a vitest in `Comet.test.ts` for the beat (4.8s/2.4s), the 45% and 62% marks, the 0.75 lane, the 3-particle minimum and kind cycling.
- [ ] 1.2 `Comet` canvas: token colours, theme redraw, tails of 7 positions, reduced motion rests gathered with no loop, stops while the page is hidden, nothing for no running changes.

## 2. Wire

- [ ] 2.1 `Controls.tsx`: `Views` takes `working`; the Agents tab shows `Comet` and carries the aria-label with both counts; remove the ringed count. `App.tsx` passes `runs.filter(working).length`.
- [ ] 2.2 `Panels.stories.tsx`: pass `working` to `Views`; a story of the mark in idle, working, mixed and needs-you states.

## 3. Docs

- [ ] 3.1 `docs/design/README.md`: the particles join the things that move at rest (needs-you pulse, Teal sweep, particles), and the mark is described in the floating groups entry in place of the needs-you badge. `CHANGELOG.md`: one Added line ending `(#198)`.
- [ ] 3.2 `just ui-test`, `just design-check`, and look at the mark in both themes in the gallery.
