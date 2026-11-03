## Why

The dot on the project mark is noisy, and the project menu overlaps the Running card on Agents messily.

## What Changes

- The mark no longer carries a dot. It still stirs on a new event; Activity keeps its count and Terminal its dot.
- The menu opens 64px from the top of the page, 320px wide on Agents (exactly over the Running card) and 268px wide on Issues (inside the Backlog column).
- While the menu is open on Agents, the Running card fades out (opacity 0, `t-ui`, pointer events off) and fades back on close.
- The mark's accessible name keeps ", new activity", the only non-visual cue left.
- The Floating groups line in `docs/design/README.md` matches.

## Capabilities

### Modified Capabilities
- `ui`: the project menu requirement.

## Impact

`ui/src/components/Controls.tsx`, `Agents.tsx`, `App.tsx`, the story and test that expect the dot, `docs/design/README.md`.
