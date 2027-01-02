## Why

The full-width line in the space's colour along the title bar's bottom edge (#363) is distracting. The person approved a mockup that puts the colour around the space's name instead (#365).

## What Changes

- The 2 px line along the title bar's bottom edge is removed.
- The space's square and name sit in a rounded badge whose background is the space's colour at 38% over the title bar. The name is in the normal foreground colour.
- The badge's tint and square follow the selected space and its configured colour, as the line did.

## Capabilities

### New Capabilities

### Modified Capabilities
- `herdr-layout`: the title bar shows the space's colour in a badge instead of a line.

## Impact

- `plugin/herdr/mods/fx-stack/main.js`: `mission()` drops the bottom border and wraps the square and name in a badge tinted by `spaceColor()`.
- `CHANGELOG.md`: the Unreleased line about the line now describes the badge.
