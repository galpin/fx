## Why

Clicking Revise on a waiting run often opens a notes box that is cut off, so the textarea and its Cancel and Send notes buttons are hard to reach (#72). The same happens for Edit message, Answer in your own words and Drop, which grow the panel the same way.

The cause is in `App.tsx`. The floating agent panel sits inside a wrapper clipped by a `clip-path` rectangle. That rectangle exists only as the start frame of the expand transition, and it is re-measured in a layout effect that runs when `App` renders. Opening the notes box changes state inside the panel, so `App` does not render and the rectangle keeps the old, shorter height. The panel's own scrolling never helps, because the wrapper hides everything below the stale rectangle. The box looks fixed whenever a poll re-renders `App`, which is why the report says "often" and not "always". Resizing the window while the panel is open does the same.

## What Changes

- Measure the panel with a resize observer, so the clip rectangle follows the panel whenever its size changes, not only when `App` renders.
- Keep the expand and collapse transition as it is.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ui`: the agent panel is never clipped below its own size while collapsed.

## Impact

`ui/src/App.tsx` only. No server, API or CLI change. The Workspace view has no Revise box and is not affected.
