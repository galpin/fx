## Why

`fx herdr` has no verb, so it doesn't say what it does to herdr. `fx herdr install` says it installs fx's layout once per machine, and leaves room for a later `fx herdr space` that sets up a repository's herdr space (#349).

## What Changes

- **BREAKING** (unreleased): `fx.sh herdr` becomes `fx.sh herdr install`, with `--replace` as before. The bare `fx.sh herdr` prints the usage; no alias, since it hasn't been released.
- Every message, test, doc and spec that names the command uses the new name. The `fx:herdr` skill keeps its name, so "run fx:herdr" in `fx check` stays.
- Not in this change: `fx herdr space`, renaming the skill.

## Capabilities

### New Capabilities

### Modified Capabilities
- `herdr-layout`: the command that installs the layout is `fx herdr install`.

## Impact

`plugin/scripts/fx.sh`, `tests/fx.test.sh`, `plugin/skills/herdr/SKILL.md`, `plugin/herdr/mods/fx-stack/main.js` (a comment), `AGENTS.md`, `openspec/specs/herdr-layout/spec.md`. The Unreleased CHANGELOG entry names only the skill, so it stays.
