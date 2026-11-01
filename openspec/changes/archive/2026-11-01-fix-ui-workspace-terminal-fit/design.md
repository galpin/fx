## Context

Terminal.tsx:144 is `min-h-0 flex-1 overflow-hidden px-2 pt-2`. `FitAddon` reads the parent's computed height and subtracts its padding. A ResizeObserver on that same element refits. If the result is a row or two too many, `overflow-hidden` clips the last rows and nothing can scroll to them.

## Decisions

- Padding moves to a `relative min-h-0 flex-1 px-2 pt-2` wrapper. The host inside is an `absolute inset-0` child of an inner `relative size-full` box, so it has no padding of its own, and no percentage height sits under a flex item, which Safari has resolved badly. Alternative left out: subtract rows by hand, which hides the cause.
- `h-dvh` replaces `h-screen` because `dvh` tracks the visible viewport. Browsers without `dvh` are older than the page's other requirements.

## Risks

- The Safari cause is unproven. If rows are still cut off after this, the next suspects are the `contents` wrapper in Workspace.tsx:96 and a missing refit when the tab turns from `hidden` to visible. Those stay out of this change until a reproduction points at them.
- `h-dvh` changes the page height wherever 100vh and the visible viewport differ. Other views fill the same box, so the effect is limited to them ending at the window edge.
