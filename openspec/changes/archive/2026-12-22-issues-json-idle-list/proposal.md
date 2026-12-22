## Why

When a space has no agents, the fx layout's right side shows only a moon and "Nothing running". That space could show what to start next: the repository's open issues and each one's next step.

## What Changes

- `fx issues --json` prints the rows `fx issues` prints (number, title, kind, stage, needs you, cost, next step) as a JSON array. The next step is still worked out in one place, by `fx issues`.
- When the shown space has no agents, the fx-stack mod's idle card lists the open issues, grouped by fx stage, each with its next step. It falls back to the moon when it has no list yet or there are no open issues.
- The mod runs `fx issues --json` through the `fx` path in `costs.json`, as it runs `fx costs --live`, about once a minute, and only while the space has no agents.
- Clicking an issue opens it on GitHub.
- When an issue's next step is `fx:triage` or `fx:go`, its row has a Triage or Go button that sends that skill to the space's Mission Control agent.

## Capabilities

### New Capabilities
- `issues-json`: `fx issues --json`, the open issues as JSON for programs such as the herdr mod.

### Modified Capabilities
- `herdr-layout`: the idle card lists the open issues while the space has no agents.

## Impact

- `plugin/scripts/fx.sh`: `issues` and its argument check, `usage`.
- `tests/fx.test.sh`: a test for `--json`.
- `plugin/herdr/mods/fx-stack/main.js`: the idle card, and a refresh on a timer.
- `plugin/skills/issues/SKILL.md` (if it lists flags), `README.md`, `CHANGELOG.md`.
