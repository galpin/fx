## Why

When `fx merge` finishes, it tells the terminal that ran `fx:go` for the issue, recorded in the change agent's `fx.from` label, that the change was merged (#281). It does so even when that terminal is in a different herdr space from the change agent. A person who starts a change from an agent in one repository's space, for a repository whose agents launch in another space, gets `#<n> merged as …` pasted into that unrelated agent's input, which then reads it as a prompt.

## What Changes

- `fx merge` tells the starting terminal only when it is in the same herdr space as the issue's change agent, read from each terminal's `herdr.space` label. Otherwise it tells no one.
- Delivery within the space is unchanged: a live starter that isn't the terminal running the merge still gets the notice.

## Capabilities

### New Capabilities
- `merge-notice`: when `fx merge` tells the session that started a change, and when it doesn't.

### Modified Capabilities

## Impact

- `plugin/scripts/fx.sh`: `tell_starter` compares the two terminals' `herdr.space` labels.
- `tests/fx.test.sh` and the fake `hc`: a starter in another space gets no notice.
- `CHANGELOG.md`: a line under Fixed.
