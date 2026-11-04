## Why

The Agents tab's particle mark moves too much, most of all when no agent is working and the only running changes are waiting for the person. It should be close to still then, and gentler while agents work.

## What Changes

- When nothing is working (every running change needs the person), the particles rest gathered with no swirl, spin or tails. The needs-you particles pulse in `--signal` every 2.2s, the "Needs you" pulse timing, independent of the beat.
- While agents work: no spin while the cluster holds, shorter tails, a smaller ring and a gentler swirl. The beat is 4.8s with or without a needs-you change; it no longer depends on needs.
- Reduced motion, stopping while the page is hidden and redrawing on theme change stay as they are.
- The design README, the ui spec and the Ladle stories are updated to match.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ui`: the requirement "The Agents tab shows agent activity as particles" changes its beat, motion and calm state.

## Impact

- `ui/src/components/Comet.tsx`, `ui/src/components/Comet.test.ts`
- `ui/src/stories/Panels.stories.tsx`
- `docs/design/README.md`
