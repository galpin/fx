## Why

The repository is being renamed from galpin/factory to galpin/fx before the next release. Everything in it that still says factory should say fx. It's too early to keep anything working for the old name.

## What Changes

- **BREAKING** The marketplace is named `fx`, so the plugin installs as `fx@fx`.
- `galpin/factory` becomes `galpin/fx` in the README's install lines, both plugin manifests' `repository`, `AGENTS.md`, `openspec/config.yaml`, the sandbox README, `fx.sh`'s comment and the `check` and `init` skills.
- **BREAKING** fx keeps its worktrees under `~/.fx`, and `FX_HOME` replaces `FACTORY_HOME`. Nothing falls back to `~/.factory` or reads `FACTORY_HOME`.
- Triage signs its comments `<sub>fx</sub>`, and its references say fx where they said factory. Their first lines, which say they're copied from skills in galpin/factory that don't exist in this repository, go.
- A CHANGELOG line under Changed says how to reinstall and that open worktrees under `~/.factory` should be merged or dropped first.
- The CHANGELOG's old entries and archived proposals stay as they are. The GitHub repository is renamed after this merges.

## Capabilities

### New Capabilities

- `fx-home`: where fx keeps its worktrees, and the setting that moves them.

## Impact

- `.claude-plugin/marketplace.json`, `plugin/.claude-plugin/plugin.json`, `plugin/.codex-plugin/plugin.json`.
- `plugin/scripts/fx.sh` (`worktree`), with a test in `tests/fx.test.sh`.
- `README.md`, `AGENTS.md`, `CHANGELOG.md`, `openspec/config.yaml`, `tests/sandbox/README.md`.
- `plugin/skills/check/SKILL.md`, `plugin/skills/init/SKILL.md`, `plugin/skills/triage/SKILL.md`, `plugin/skills/triage/references/triage-issue.md`, `plugin/skills/triage/references/review-required.md`.
- People's worktrees under `~/.factory` aren't moved or found; they merge or drop open changes before upgrading.
