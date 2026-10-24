## Context

`App.tsx` wraps the collapsed `AgentPanel` in a box whose `clipPath` is `inset(...)` sized to the panel, and switches it to `inset(0 round 12px)` when expanded. `clip-path` cannot animate from `none`, so the sized rectangle is the start frame of the expand transition. It is stored in state by a layout effect with no dependency list, which only runs when `App` renders.

## Decision

Replace that effect with a `ResizeObserver` on the panel element that stores the same rectangle on every size change, and stops updating while expanded, as today. The rectangle's value and the transition do not change. Only when it is measured does.

## Alternatives

- **Lift the Revise mode into `App`.** It would force a render, but it moves view state up and still misses window resizes.
- **Drop the clip while collapsed.** It cannot animate the expand from nothing, so it loses the transition the issue says to keep.

## Risks

- While the box opens, the clip rectangle follows the panel through the existing clip-path transition, so the new height may show a moment late. If that reads as a flicker, the build turns the transition off for collapsed resizes. This is for the builder to check in the running app.
- The test setup is Node-only with no DOM, so a unit test cannot cover this. Checking is by hand in the running app.
