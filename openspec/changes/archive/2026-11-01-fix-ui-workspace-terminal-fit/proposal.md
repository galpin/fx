## Why

In a run's Workspace, the Terminal tab cuts off its bottom rows when output scrolls (#167, Safari), and the cut-off rows can't be scrolled to. The terminal is sized to rows that don't fit the space it is given, and the window edge clips the rest.

The cause is not confirmed; the screenshot could not be read and nothing was reproduced in Safari. Two things in the layout are likely. `Terminal.tsx` puts `pt-2` on the element xterm's `FitAddon` measures, so the fit depends on how the browser reports padding. `App.tsx` sizes the page with `h-screen` (100vh), which Safari can resolve taller than the visible window. This change removes both and checks the result.

## What Changes

- `Terminal.tsx`: the padding moves to an outer box, and xterm's host fills that box with no padding of its own, so `FitAddon` measures exactly the space the rows get.
- `App.tsx`: the page is `h-dvh` instead of `h-screen`, so the Workspace ends at the visible window edge.
- The project Terminal modal uses the same component and gets the same fix. No behaviour changes.

## Impact

- `ui/src/components/Terminal.tsx`, `ui/src/App.tsx`.
- Spec: `ui` gains one requirement.
- No server change.
