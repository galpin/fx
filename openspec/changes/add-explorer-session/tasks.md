## 1. The role

- [x] 1.1 Add `Role::Explorer` and `Stage::Explore` in `src/report.rs`, `roles/explorer.md`, and `(Role::Explorer, &[Stage::Explore])` to `CHANGE` in `src/roles.rs` (length 8). Check `fx roles` and the roles tests, and `fx costs` with the new names.

## 2. The breakdown and its actions

- [ ] 2.1 Add `src/explore.rs` with the breakdown (outline, drafts, Later lines, id counters), the action type, parsing of the reply's json block, `apply` in order with per-action refusals, and the single `check` for item rules. Unit tests: order, ids never reused, position, move between lists, unknown id, `#` ids refused, missing and malformed blocks.

## 3. What the session needs from existing code

- [ ] 3.1 Add the `on_tool` hook to `acp::converse` and `record`; pass `None` from `bot::run` and `init`. Test that the hook sees a tool title.
- [ ] 3.2 Pull the attempt and cost writing out of `bot::run`'s `end` closure into a function `explore` can call. `run`'s tests must still pass unchanged.

## 4. The session

- [ ] 4.1 In `src/explore.rs`, add `Session` (shared state, channel, busy flag) and the thread running `converse` with the `next` callback from the design, building the prompt from the parent, sub-issues, Later lines and drafts. On end, write the ledger records and remove the session.
- [ ] 4.2 Add `explores` to `Driver` in `src/ui.rs`; close and join sessions at shutdown.
- [ ] 4.3 Add start: refuse a live change, relabel to `fx: parent`, rewrite the body with `parent::render`, spawn the session.

## 5. The API

- [ ] 5.1 Add the four routes in `src/api.rs`, with 404 and 409, and the state JSON.
- [ ] 5.2 Tests in `tests/ui.rs` on `Sandbox::script`: a session over several messages with actions applied, a malformed block reported back, 409 while busy, start refused on a live change, an issue made a parent, close, and the explore attempt in the costs file.

## 6. Finish

- [ ] 6.1 Add the CHANGELOG line under Added (#148). Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`.
