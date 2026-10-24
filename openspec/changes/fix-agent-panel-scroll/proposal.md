## Why

The agent panel never scrolls. On a change with a long commit message, clicking Merge opens merge mode, and the "Merge as one commit?" row falls below the panel's clipped edge. The wheel does nothing, a click aimed at the hidden button lands on the floor and closes the panel, and Merge looks broken (seen on #66, issue #76).

The cause: the panel wrapper in `App.tsx` has `max-h-full` but no definite height, so the aside's `h-full` resolves to `auto`. The aside grows to its content, never overflows, and the wrapper clips it.

## What Changes

- Make the panel wrapper a flex column and give the aside `min-h-0`, so the aside shrinks to the wrapper's `max-h-full` and its `overflow-y-auto` takes effect. This covers every mode of the panel, since they share the aside.
- In merge mode, render the "Merge as one commit?" row before the commit message, so the question is in view on a small viewport.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ui`: the agent panel scrolls when its content is taller than the stage, and merge mode shows the confirmation before the message.

## Impact

- `ui/src/App.tsx`: classes on the panel wrapper.
- `ui/src/components/AgentPanel.tsx`: classes on the aside, row order in the merge branch.
- No API, CLI or data change.
