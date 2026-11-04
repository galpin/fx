## Why

The Agents tab shows a ringed count only when a change needs you, so nothing on the page says that agents are working. A small particle mark, a comet of particles, can show agent activity whenever there is any, and speed up when a change needs you.

## What Changes

- Replace the ringed needs-you count on the Agents tab with a 20px canvas after the word Agents: one particle per running change (at least 3), Teal for a change an agent works on, orange for one that needs you.
- The particles spiral in from a ring, hold gathered, then spiral out on a beat of 4.8s, or 2.4s once any change needs you. Each draws a fading tail.
- With no running changes nothing shows. Under reduced motion the particles rest gathered with no tails. Drawing stops while the page is hidden.
- `Views` takes the working count beside `needsYou`; the tab's aria-label gives both counts.
- `docs/design/README.md` lists the particles among the things that move at rest and describes the mark with the floating groups.
- A Ladle story shows idle, working, mixed and needs-you states.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ui`: the Agents tab shows the particle mark instead of the needs-you count.

## Impact

`ui/src/components/Controls.tsx`, a new `ui/src/components/Comet.tsx` (with a test of the pure particle maths), `ui/src/App.tsx`, `ui/src/stories/Panels.stories.tsx`, `docs/design/README.md`, `CHANGELOG.md`. No server or API change.
