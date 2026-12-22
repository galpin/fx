## Why

The fx herdr layout and its `fx-stack` mod live only in `~/.config/herdr-app`, yet they read fx's `costs.json`, run `fx costs --live` and depend on fx's terminal labels. They should ship with fx, at fx's version, so a plugin update brings a mod that matches the fx it talks to (#342).

## What Changes

- `plugin/herdr/` holds `mods/fx-stack/` (main.js, mod.json and its five SVGs), `layouts/fx.json` (today's `fx-focus` layout, renamed `fx`) and `keys.json` with only the `layout:fx` section. The older stacked `fx` layout is dropped. They share fx's version and CHANGELOG.
- New command `fx.sh herdr`, with an `fx:herdr` skill, installs them by copying into herdr's folder (`$HERDR_APP_HOME`, by default `~/.config/herdr-app`):
  - copies the mod folder over `mods/fx-stack/`;
  - copies the layout to `layouts/fx.json`, unless the person edited the one there: then it stops and says so, and the skill asks the person before running `fx.sh herdr --replace`;
  - sets the `layout:fx` section of `keys.json` and leaves every other section as it was;
  - runs `herdr-app check mods/fx-stack`.
  Running it again changes nothing; after a plugin update it upgrades.
- `costs.json` gains `"version": 1`. The mod shows "update fx" when it reads a higher version.
- The mod's `mod.json` names the lowest herdr-app it runs on, and `fx.sh herdr` refuses an older herdr-app.
- The mod finds fx's folder from an `fx_home` prop that `fx.sh herdr` writes into the layout when `FX_HOME` is set, and its title, Mission Control, comes from the layout's props, as it already does.
- `fx check` says when the layout is not installed or differs from this fx, and `fx:init` offers to run `fx:herdr`.
- At the person's request on the pull request, the mod also changes in ways the person sees:
  - the selected agent's bar links to its issue and to the last pull request that closes it, found with `gh issue view` at most once a minute;
  - the title bar shows the space's coloured square and name, in its colour, left of Mission Control, in place of the radar icon;
  - the tab keys (⇧⌘] and ⇧⌘[, ctrl-tab and ctrl-shift-tab) step through Mission Control, each of the space's agents shown on the right, then its other tabs. Mission Control stays pinned on the left. ⌘] and ⌘[ stay herdr's, because its menu takes them first.
- Not in this change: renaming Mission Control, and symlinking.

## Capabilities

### New Capabilities
- `herdr-layout`: fx ships its herdr layout, mod and keys, and `fx.sh herdr` installs and upgrades them by copying.

### Modified Capabilities
- `issue-cost`: `costs.json` carries a `version`.

## Impact

- New `plugin/herdr/`, `plugin/skills/herdr/SKILL.md`.
- `plugin/scripts/fx.sh`: the `herdr` command and `usage`.
- `plugin/scripts/cost.sh`: `write_costs` adds `version`.
- `tests/fx.test.sh`, `README.md`, `CHANGELOG.md`, `AGENTS.md` (layout list).
- The person's herdr folder: `mods/fx-stack/`, `layouts/fx.json` and `keys.json`. Their old `layouts/fx-focus.json` and its keys section are left for them to delete.
