## Why

In the `fx` herdr layout the only sign of the shown space's colour is a 10 px square and the space's name in the title bar. With several spaces open it is easy to lose track of which one you are in (#363).

## What Changes

- The `fx` layout's title bar gets a 2 px line in the shown space's colour along its whole bottom edge, in fx spaces and plain spaces alike.
- The line uses the same colour as the square and name, from herdr's `space.colors`, so it follows the selected space and changes when the person changes that space's colour.
- The title bar's background, text and buttons are unchanged, so they stay as readable as they are today.

## Capabilities

### New Capabilities

### Modified Capabilities
- `herdr-layout`: the title bar carries an accent in the shown space's colour.

## Impact

- `plugin/herdr/mods/fx-stack/main.js`: `mission()` adds a bottom border coloured by `spaceColor()`.
- `CHANGELOG.md`: a line under Changed.
