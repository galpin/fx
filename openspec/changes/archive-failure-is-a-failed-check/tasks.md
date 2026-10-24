## 1. Failed archive is a failed check

- [ ] 1.1 In `land()` in `src/merge.rs`, replace the `bail!` on a failed `openspec archive` with a `Checked` event failed on `archive`, output `tail(&output, CHECK_OUTPUT)`, appended to the log, returning `Ok(true)`. Make `CHECK_OUTPUT` in `src/drive.rs` visible to `merge.rs`.
- [ ] 1.2 Append the full archive output to the checks transcript the way `run_checks` does, if it takes a few lines.
- [ ] 1.3 Add a test that a failing archive appends a `Checked` event with `failed: Some("archive")` and does not error, modelled on the failed `test` check in `src/change.rs`. Run `cargo test`.

## 2. Conflict goal

- [ ] 2.1 Add the sentence to the conflict goal in `land()`: if `{base}` changed a spec under `openspec/specs` that this change also modifies, refresh the delta under `openspec/changes/<name>/specs` so it carries the base's text and scenarios. Use the change's proposal name.
- [ ] 2.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
