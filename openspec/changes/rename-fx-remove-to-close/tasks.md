## 1. Rename the command

- [ ] 1.1 In `src/main.rs`, rename the `Remove` variant to `Close` (keeping its doc comment) and dispatch it to `drive::confirm_close`.
- [ ] 1.2 In `src/drive.rs`, rename `remove` to `close` and `confirm_remove` to `confirm_close`; the prompt reads `Close #N?`, the done message `closed #N as not planned`, and the error `closing an issue needs you at a terminal to confirm`.
- [ ] 1.3 In `src/api.rs`, call `drive::close`.
- [ ] 1.4 In `tests/change.rs`, run `fx close` instead of `fx remove`, and rename the test `removing_refuses_while_a_change_is_live` to match.

## 2. Docs

- [ ] 2.1 In README.md, change the command table row (and its anchor) and the `### fx remove` section to `fx close`, including the `Close #12?` prompt text.
- [ ] 2.2 Add a line under Changed in CHANGELOG.md: `fx remove` is now `fx close` (#122).

## 3. Check

- [ ] 3.1 Run the test suite; confirm `fx --help` lists `close` and not `remove`, and `fx close --help` prints the description.
