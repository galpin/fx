## 1. Settings

- [x] 1.1 In `src/settings.rs`, add `#[serde(default)] pub env: BTreeMap<String, String>` to `Agent`; add a settings test that `env` parses, merges per variable across two layers, and that a numeric value is an error naming the file
- [x] 1.2 Fix any `Agent { .. }` literal that now needs `env`, and check `fx settings` shows `env`

## 2. Process

- [x] 2.1 In `src/acp.rs`, add a function that builds the `AcpAgent` from an `Agent` (parse `command`, `into_config().envs(&agent.env)`, `AcpAgent::new`) and use it in `converse`
- [x] 2.2 Add a test in `src/acp.rs` that the built agent's `config().environment()` holds the `env` entries, and one that runs a command writing its environment to a temp file (e.g. `sh -c 'env > FILE'`) through that function's process and finds the variable

## 3. Docs

- [x] 3.1 In `README.md` under "Agents, over ACP", show an `env` example and note that a committed repository file should not hold secrets
- [x] 3.2 Run `cargo test` and the repo's checks
