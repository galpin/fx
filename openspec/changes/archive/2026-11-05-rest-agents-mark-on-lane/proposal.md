## Why

When no agent works and a change needs you, the Agents tab mark gathers its particles at a 1.2px radius. At 20px that reads as one smudge. Resting them on the needs-you lane lets each one be seen.

## What Changes

- In the calm state (no agent working, a change needs you) the particles rest evenly spaced on the needs-you lane, 0.75 of the ring radius (about 3.75px), the first at the top, as dots of about 1.4px. Only their opacity pulses, every 2.2s. Under reduced motion they rest on the ring at full opacity.
- The count (one per change, at least 3) and the working motion are unchanged.
- The design README's Floating groups line, the ui spec and the Comet story say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the Agents tab particle mark's resting state.

## Impact

- `ui/src/components/Comet.tsx`, `ui/src/components/Comet.test.ts`
- `ui/src/stories/Panels.stories.tsx`
- `docs/design/README.md`
