## 1. Record the fx build

- [x] 1.1 Add `build.rs`: compute the value as in `examples/eval.rs`, fall back to `CARGO_PKG_VERSION`, emit `FX_COMMIT` and the `rerun-if-changed` paths.
- [x] 1.2 Add `pub const FX` in `src/log.rs`. Add `fx` to `AttemptEnded` and `Cost`, both `#[serde(default)]`. Set both from `FX` in `src/bot.rs`.
- [x] 1.3 Tests in `src/log.rs`: a ledger line carries `fx`; an old ledger line and an old `attempt_ended` without it load as empty. Run `cargo test`.

## 2. Record the base commit

- [x] 2.1 Add `base_sha` to `Started`, `#[serde(default)]`. In `start()` in `src/drive.rs`, run `git rev-parse` on the base before `worktree add`, build the worktree from that SHA, and record it.
- [x] 2.2 Update `Started` literals in tests. Add tests: a started line without `base_sha` loads, and a started change records the SHA `base` pointed at. Run `cargo test`.

## 3. Docs

- [x] 3.1 Update `docs/concepts.md` (ledger example and bullets, the log section, and a line that the dirty marker is as of the last build) and the README ledger line.
- [x] 3.2 Run `cargo clippy -- -D warnings`, `cargo fmt`, and `openspec validate record-fx-and-base-commit --strict`.
