## Why

`fx:check` reports whether Claude Code and Codex have the skills fx needs, but says nothing about pi. Run from pi, it can't show that pi has pstack's and ponytail's skills but not OpenSpec's. The README admits the gap.

## What Changes

- `fx check` shows a `pi` column when `pi` is on PATH, next to the `claude` and `codex` columns. When none of the three is on PATH, it shows all three.
- pi sees a skill in `.pi/skills` and `.agents/skills` in the repository, `~/.pi/agent/skills` and `~/.agents/skills`, or in a package pi installed under `~/.pi/agent/git` or `~/.pi/agent/npm`.
- The verify-skill hint for `.agents/skills` names pi as well as Codex.
- The check skill's description and the README name pi, and the README drops "`fx:check` doesn't look for pstack's or ponytail's skills in pi yet."

## Capabilities

### New Capabilities

- `check`: what `fx check` reports about each agent's skills.

## Impact

- `plugin/scripts/fx.sh`: `check`, `skill_dirs`, `plugin_dirs`.
- `plugin/skills/check/SKILL.md`, `README.md`, `CHANGELOG.md`.
- Tests: `tests/fx.test.sh` gets `check` cases and `tests/fakes/pi`.
