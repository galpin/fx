## Context

`Agent` in `src/settings.rs` has `deny_unknown_fields`, so `env` is rejected today. `converse` in `src/acp.rs` starts the process with `AcpAgent::from_str(command)`. The ACP crate (3.4.0) lets a built config take variables: `AcpAgent::into_config()` and `AcpAgentConfig::envs(..)`, applied with `Command::envs`, which adds to the inherited environment.

## Decisions

- `env: BTreeMap<String, String>` with `#[serde(default)]`, matching how `meta` is declared. Non-string values fail deserialization, naming the file like any other bad value.
- Build the process as `AcpAgent::new(AcpAgent::from_str(command)?.into_config().envs(&agent.env))`, in a small function in `src/acp.rs` that tests can call. A variable in `env` wins over a leading `NAME=value` in `command`.
- Layer merging needs no code: objects already merge key by key, so `agents.<name>.env` merges per variable, and a later layer's value for the same name replaces the earlier one. A test confirms it.
- Values are literal; no expansion.
- `fx settings` prints agents as JSON of the struct, so it shows `env` once the field exists (the build confirms this).
- Docs note that a repository settings file is committed, so secrets belong in a personal file.
