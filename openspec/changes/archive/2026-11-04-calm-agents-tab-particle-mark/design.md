## Decisions

- **Calm state:** `working === 0 && needs > 0`. A mixed case (some working, some needs) counts as agents working. `Comet` passes a `calm` flag to `paint`.
- **Beat:** `beat()` takes no argument and returns 4800. The 2.4s needs-you beat goes.
- **Calm drawing:** every particle sits at the gathered radius and the base angle, with one dot and no tail, no cluster turn. Needs-you particles pulse their alpha between 0.45 and 1 as a cosine of `time / 2200`, so the pulse does not depend on the 4.8s phase. Reduced motion draws the same rest pose at full alpha, with no animation.
- **Gentler working motion:** drop the constant cluster spin (`TURN`), so the cluster turns only through the swirl while particles move in and out. `RING` 6.5 → 5, working swirl 1 → 0.5 turns-of-pi, needs swirl 1.5 → 0.75, `TAIL` 7 → 3. The needs lane stays at 0.75 of the ring. In/hold timings (45% / 62%) stay.
- **Unchanged:** the effect's reduced-motion, `visibilitychange` and theme `MutationObserver` handling; which changes count as running.
