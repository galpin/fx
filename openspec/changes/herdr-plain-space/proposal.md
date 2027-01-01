## Why

While the `fx` layout is selected, every space gets fx's right-hand panel and its tab handling: the first tab is Mission Control, agent tabs move to the right, and the tab keys step through agents. A person who also wants an ordinary Herdr space, for a repository fx doesn't work on or just for shells, has no way to have one without switching layouts.

## What Changes

- The `fx` title bar gets a panel button (herdr's `panel-right` icon) at its right end, bright in a space that uses fx and dim in a plain one. Clicking it turns fx off for that space only; clicking it again turns fx back on. The choice is kept per space in herdr's shared state, so it survives a restart.
- In a space with fx off (a plain space):
  - the right-hand panel (cost card, issues or agents board, selected agent) is hidden and the left takes the whole width;
  - the title bar shows the space's name, the new-tab button and the panel button, but not "Mission Control" or the zoom button, and a chip for every tab;
  - selecting a tab shows that tab, even one running an fx agent: the mod no longer sends it back to the first tab;
  - the tab keys (⇧⌘[ ⇧⌘], ⌃Tab) go to the previous and next tab, and ⇧⌘↩ does nothing;
  - the mod doesn't read costs or run `fx issues --json` for it.
- In a space that uses fx, the chips for the tabs a person made move from the right end of the title bar to just after "Mission Control", where they are easy to see.
- Selecting a space with fx on brings back its fx view as before: Mission Control on the left, the panel on the right.

## Capabilities

### New Capabilities

### Modified Capabilities
- `herdr-layout`: a space can turn fx off, and a plain space behaves as an ordinary Herdr space.

## Impact

- `plugin/herdr/mods/fx-stack/main.js`: the switch, and a plain-space check in the title bar, `sync()`, the tab redirect, the tab and zoom keys, and the cost and issue refreshes.
- `README.md`: one line on the switch where it describes the layout.
- `CHANGELOG.md`.
- No change to `fx.sh`, the layout file or the keys.
