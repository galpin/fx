## 1. Fix

- [x] 1.1 In `src/gh.rs`, add `is_gone(&anyhow::Error) -> bool`, true when the message holds "Could not resolve to an Issue", with a unit test
- [x] 1.2 In `src/drive.rs` `decide`, take the `Decision::Drop` path before `gh.view`
- [x] 1.3 In `drop_now`, ignore a `gh.label` error when `is_gone`; return any other
- [x] 1.4 Test `drop_now` with a missing worktree and a deleted issue (fake `gh`) leaves the change out of `log::live`; and a non-gone label error still errors
- [x] 1.5 Add a Fixed line to `CHANGELOG.md` ending `(#189)`; run `cargo test` and `cargo clippy -- -D warnings`
