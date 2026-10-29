## 1. Rename the command

- [x] 1.1 In `src/main.rs`, rename the `Remove` variant to `Close` (keeping its doc comment) and dispatch it to `drive::confirm_close`.
- [x] 1.2 In `src/drive.rs`, rename `remove` to `close` and `confirm_remove` to `confirm_close`; the prompt reads `Close #N?`, the done message `closed #N as not planned`, and the error `closing an issue needs you at a terminal to confirm`.
- [x] 1.3 In `src/api.rs`, call `drive::close`.
- [x] 1.4 In `tests/change.rs`, run `fx close` instead of `fx remove`, and rename the test `removing_refuses_while_a_change_is_live` to match.

## 2. Docs

- [x] 2.1 In README.md, change the command table row (and its anchor) and the `### fx remove` section to `fx close`, including the `Close #12?` prompt text.
- [x] 2.2 Add a line under Changed in CHANGELOG.md: `fx remove` is now `fx close` (#122).
- [x] 2.3 In openspec/specs/cli/spec.md, rename the requirement to "Close an issue" and use `fx close` in it and its scenarios, adding the no-`remove` rule and the old-name scenario from the delta.

## 3. Check

- [x] 3.1 Run the test suite; confirm `fx --help` lists `close` and not `remove`, and `fx close --help` prints the description.
