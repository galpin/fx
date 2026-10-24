## Context

The panel wrapper is `absolute right-0 top-0 max-h-full max-w-full overflow-hidden`. Its height is `auto`, capped by the stage. The aside inside is `h-full overflow-y-auto`, and a percentage height against an `auto` parent computes to `auto`.

## Decisions

- Add `flex` to the wrapper and `min-h-0` to the aside, as the reporter proposed. A flex item with `min-h-0` can shrink below its content height to fit the wrapper's cap, and `overflow-y-auto` then scrolls. Drop `h-full` from the aside if it is not needed once the wrapper is flex, since it is the class that failed to resolve. Keep the wrapper's `overflow-hidden` so the rounded corners clip.
- Swap the order of the `pre` and the confirmation row in the merge branch. No new component.

## Risks

- The panel's header should scroll away with the content, as it does today. Do not make it sticky.
- Check the expand animation and the clip-path on the parent are unaffected, since the wrapper's display changes.
