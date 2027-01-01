## Why

The `fx` layout lists the repository's open issues only while the shown space has no agents. As soon as an agent starts, the list disappears and the mod stops fetching it, so a person can't see what else is waiting, or start the next issue from its Go button, while something is building.

## What Changes

- The issues card stays in the right-hand panel whether or not the space has agents. It is titled "Issues" with its count, and the agents board below is titled "Agents" with its count. It is hidden only when an agent or Mission Control is zoomed, or the space is plain, as today.
- The mod keeps running `fx issues --json` while the space has agents, on the same triggers: when the card is first drawn, after a merge and about once a minute.
- How the right-hand panel shares its height, top to bottom:
  - the cost card, 58 px as today;
  - the issues card. With no agents it fills the rest, as today. With agents it is as tall as its rows, up to 240 px (about eight rows); past that it scrolls inside the card;
  - the agents board, as tall as its lanes, as today;
  - the selected agent, which takes what is left, at least 120 px as today.
- While the space has agents and there are no open issues, or none have loaded yet, the issues card is hidden instead of showing the "Nothing running" moon.

## Capabilities

### New Capabilities

### Modified Capabilities
- `herdr-layout`: the issues card shows while agents run, with a maximum height.

## Impact

- `plugin/herdr/mods/fx-stack/main.js`: `sync()` keeps `fx-idle-card` shown and sizes it while there are agents, with the issue rows in its key; `refreshIssues()` no longer skips spaces with agents.
- `README.md`: the `fx:herdr` row.
- `CHANGELOG.md`.
- No change to `fx.sh`, the layout file or the keys.
