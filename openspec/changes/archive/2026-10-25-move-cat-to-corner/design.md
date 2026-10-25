## Context

`drawCat` anchors the cat at `P(0, 3, 0.02)`, the floor centre. That one point sets where it is drawn, its scale, the click target in `underCat`, and the hover check. Runs sit in lane columns across the whole floor. Running runs stack from the front towards z = 5.7 as more arrive. The right end of the merge lane holds the fewest.

## Decisions

- **Back right corner.** The anchor is the world point (HALF - 0.9, DEPTH - 1). The back is empty until many changes run, and the right side is where merged changes leave, not where new ones land. The left side is busy, because runs land at its edge and "Needs you" fills the front. Every corner shares a lane column with some change, so the cat is kept clear in depth instead: it sits at z = DEPTH - 1, behind the running rows.
- **Smaller.** The cat is drawn at 0.7 of the scale it has now, so its width and the hearts and zzz that rise from it stay inside the floor's outline. The anchor is the only thing that moves it, so the hit and hover areas follow it.
- **Running changes make room.** While the cat is summoned, the running rows stop 1.1 short of the cat's z instead of at 5.7, so they close up and never reach it. Rows ease back out when it is dismissed.
- **Fits the real floor.** The cat's body stays inside the floor outline at its row, and its hearts and zzz stay on the canvas, in both camera presets. `Cat.test.ts` checks this against the real perspective projection, not a stand-in.
- **Anchor lives in `Floor.tsx`.** `Floor.tsx` owns `HALF` and `DEPTH`, so it passes the anchor into `drawCat` rather than `Cat.ts` importing them back.
- **Leaving in place.** The particles collapse into the anchor and fade, so the cat leaves from where it sleeps. This drops the fixed exit point at the left edge.

## Risks

- With very many running changes the rows close up tightly while the cat sleeps. The person can dismiss it. Shrinking the lanes would be out of scope.
- The design prototype keeps the centred cat. It is history and is left alone.
