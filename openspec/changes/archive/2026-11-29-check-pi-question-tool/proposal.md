## Why

A pi agent waiting on a question shows as blocked in herdr, and so in `fx:issues`, only when pi has the question tool `rpiv-ask-user-question` and the `pi-herdr-ask-user-bridge` extension that reports its waits to herdr. Without them the agent looks idle or working, and nothing tells the person. The README names both, but `fx:check` doesn't look for them.

## What Changes

- When `pi` is on PATH, `fx check` adds a `pi:` section saying `ok` or `missing` for `rpiv-ask-user-question` and `pi-herdr-ask-user-bridge`, each with what is lost without it and its `pi install` line.
- Both are optional, like `jq`: missing either is a warning and doesn't fail `fx check`.
- Only `rpiv-ask-user-question` counts as a question tool, because the bridge reports only its waits. Other pi question extensions (`pi-ask-user`, `pi-interview`, `@fitchmultz/pi-ask-question`) have no bridge, so they wouldn't make an agent show as blocked.
- A package counts as installed when it is under `~/.pi/agent/npm/node_modules`, where `pi install npm:<package>` puts it, or in a repository folder of the same name under `~/.pi/agent/git`, where `pi install git:` puts it.

## Capabilities

### Modified Capabilities

- `check`: adds what `fx check` reports about pi's question tool and herdr bridge.

## Impact

- `plugin/scripts/fx.sh`: `check`.
- `README.md` (the pi section says `fx:check` reports both), `CHANGELOG.md`.
- Tests: `tests/fx.test.sh` gets `check` cases.
