## Why

The fx layout's agent list shows "fx" in place of the issue's title. The mod takes the title from the change agent's terminal title and drops its trailing issue number, and Claude Code titles the terminal with its session name, `fx #<issue>`, which leaves "fx".

## What Changes

- `fx go` labels the change agent's terminal `fx.title=<issue title>`, using the title it already fetches from GitHub.
- The fx-stack mod shows that label next to the issue number, for the change agent and its reviewer. For an agent started before this change, with no label, it falls back to the terminal title as now.

## Capabilities

### New Capabilities

### Modified Capabilities
- `herdr-layout`: the agent list shows each agent's GitHub issue title.

## Impact

- `plugin/scripts/fx.sh`: `go` and `start_agent`.
- `plugin/herdr/mods/fx-stack/main.js`: `titleOf`.
- `tests/fx.test.sh`: a test that `go` passes the label.
