## Why

Some agents are configured through environment variables, such as `OLLAMA_HOST` for `opencode` or `CLAUDE_CONFIG_DIR` for Claude Code. Today an agent entry has only `command`, `mode` and `meta`, so a person cannot set them per agent.

## What Changes

- An agent entry under `agents` accepts an optional `env` object of string names to string values, in any settings file layer.
- Each time factory starts that agent, the process runs with those variables set on top of factory's own environment.
- An agent without `env` behaves as today.

Out of scope: variables for every agent or for factory itself, expanding `$HOME` or `~` in values (values stay literal), any change to `command`, `mode` or `meta`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `settings`: an agent entry may carry an `env` map.

## Impact

- `src/settings.rs`: `Agent` gains `env`.
- `src/acp.rs`: the agent process is built with `env` set.
- `openspec/specs/settings/spec.md`, `README.md`: describe `env`.
