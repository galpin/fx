## 1. The floor

- [x] 1.1 `ui/src/components/Floor.tsx`: the camera and projection for five lanes, `drawFloor` with lane fills, grid, needs-you band, lane labels and row labels; the frame loop and resize handling; the canvas `aria-hidden`.
- [x] 1.2 Swarms from runs: sync, particles, calm orbit, the pulse for needs you, trails and ticks, labels by the label rule, leaving animation; under reduced motion the particles snap to their targets.
- [x] 1.3 The deck: the next queued card, the card flight on a start, the spawn burst.
- [x] 1.4 Hit testing and selection; the angled/overhead toggle with auto overhead past twelve.
- [x] 1.5 `App.tsx`: the Agents layer renders the floor, the toggle and the panel; the loop pauses when the view is not Agents.

## 2. Checks

- [x] 2.1 `just ui`, commit `ui/dist`; `cargo test` and `openspec validate add-ui-floor --strict` pass.
- [x] 2.2 Run the design-language check on changed files and fix every error.
- [x] 2.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 2.4 Verify reduced motion and keyboard access.
