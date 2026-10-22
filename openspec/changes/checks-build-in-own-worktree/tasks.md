## 1. Settings

- [ ] 1.1 In `.factory/settings.jsonc`, drop `CARGO_TARGET_DIR=$HOME/.factory/target/factory` from `lint` and `test`, and rewrite the comment to say each worktree builds into its own `target`
- [ ] 1.2 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` in the worktree to confirm they pass with the default target
