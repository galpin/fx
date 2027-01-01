## Why

The `fx` title bar labels the space's first tab with a fixed "Mission Control" that the person can't change. Every other tab in the title bar shows its Herdr name, so the first tab should too.

## What Changes

- The title bar shows the first tab as a chip with its Herdr tab name, like the other tabs: selected when it is the active tab, and clicking it selects it. Herdr names an unnamed first tab "1".
- The fixed "Mission Control" label goes. The layout's `fx-top` block keeps a `title` prop, now `true`, since it picks the title-bar view and the cost refresh; installed layouts that still say `"Mission Control"` keep working.
- The idle card's Triage and Go tooltips name the first tab by its Herdr name instead of "Mission Control".
- Issue actions still go to the first tab, and agents show as before.

## Capabilities

### New Capabilities

### Modified Capabilities
- `herdr-layout`: the title bar's first chip is the first tab, by its Herdr name.

## Impact

- `plugin/herdr/mods/fx-stack/main.js`: `mission()`, `p_title()` and the Ask tooltip.
- `plugin/herdr/layouts/fx.json`: the `fx-top` title prop.
- `README.md` and `CHANGELOG.md`.
