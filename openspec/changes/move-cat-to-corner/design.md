## Context

`drawCat` anchors the cat at `P(0, 3, 0.02)`, the floor centre. That one point sets where it is drawn, its scale, the click target in `underCat`, and the hover check. Runs sit in lane columns across the whole floor. Running runs stack from the front towards z = 5.7 as more arrive. The right end of the merge lane holds the fewest.

## Decisions

- **Back right corner.** The anchor is the world point (HALF - 0.9, DEPTH - 0.8). The back is empty until many changes run, and the right side is where merged changes leave, not where new ones land. The left side is busy, because runs land at its edge and "Needs you" fills the front. Every corner shares a lane column with some change, so no spot is free at all times, and this one is free most often.
- **Smaller.** The cat is drawn at 0.7 of the scale it has now, so its width and the hearts and zzz that rise from it stay inside the floor's outline. The anchor is the only thing that moves it, so the hit and hover areas follow it.
- **Hearts and zzz clear the top.** They rise about 76 scaled pixels above the cat. At the back edge the floor sits well below the top of the canvas, so they stay on the canvas. The build checks this in the gallery.
- **Anchor lives in `Floor.tsx`.** `Floor.tsx` owns `HALF` and `DEPTH`, so it passes the anchor into `drawCat` rather than `Cat.ts` importing them back.
- **Leaving in place.** The particles collapse into the anchor and fade, so the cat leaves from where it sleeps. This drops the fixed exit point at the left edge.

## Risks

- With many running changes the back rows reach the corner. The cat is drawn first, so changes cover it and it never covers them. The person can dismiss it. A fixed clear zone would mean shrinking the lanes, which is out of scope.
- The design prototype keeps the centred cat. It is history and is left alone.
