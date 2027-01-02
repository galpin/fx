## Why

A fresh fx space can show "Nothing running" even though its repository has open issues. The fx-stack mod takes the fx script's path and the repository's name from `costs.json`, which exists only after `fx:costs` or a merge, and it skips the issue fetch when that file is missing.

## What Changes

- `fx herdr install` writes the path of the fx script it runs as an `fx` prop on the layout's title and sync blocks. It also writes `fx_home` to both blocks. Until now it wrote `fx_home` only to the title block, so the issue fetch in the sync block ignored a custom `FX_HOME`.
- The mod takes the repository's `owner/name` from the checkout's origin, as it already does to find the cost folder, and no longer from `costs.json`.
- In a local space, the mod runs `fx issues --json` through the installed `fx` path. In a remote space, where that path need not exist, and for a layout installed by an older fx that has no `fx` prop, it keeps using the path in `costs.json`.
- The cost card and the post-merge refresh still read `costs.json`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `herdr-layout`: the issue list loads without `costs.json` in a local space.

## Impact

- `plugin/scripts/fx.sh`: `herdr`.
- `plugin/herdr/mods/fx-stack/main.js`: `costDir`, `refreshIssues`.
- `tests/fx.test.sh`: install writes the `fx` and `fx_home` props.
