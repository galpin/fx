## 1. Selection

- [ ] 1.1 In `src/issues.rs`, split the `not triaged` test out of `standing` and add `pub fn untriaged(ctx) -> Result<Vec<u64>>` returning the open issues that pass it, in ascending order. `fx issues` output must not change.

## 2. Command

- [ ] 2.1 In `src/main.rs`, add `--all` to `Command::Triage`: conflicts with issue numbers, and the numbers are required unless it is given. Update the help text.
- [ ] 2.2 With `--all`, resolve the list via `issues::untriaged`; print `Nothing to triage` and return `Ok` when empty, otherwise print the count. Run the existing loop without offering `Shape it now?`, even for one issue.

## 3. Tests

- [ ] 3.1 In `tests/triage.rs`, with a scripted agent and a fake `gh`, add a test where `--all` triages the untriaged issues and leaves alone one with a verdict, one stale, one with a live change and one queued.
- [ ] 3.2 Add tests for nothing to triage (success, says so), `--all` with a number (fails), `fx triage` with neither (fails), and `--all` matching one ready issue (no `Shape it now?`).

## 4. Docs

- [ ] 4.1 Describe `--all` in the README's `fx triage` section and command table.
- [ ] 4.2 Run `cargo test`, `cargo clippy -- -D warnings` and `cargo fmt`.
