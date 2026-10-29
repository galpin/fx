## 1. Rename the command

- [x] 1.1 In `src/main.rs`, rename `Command::Remove` to `Command::Close` and its dispatch
- [x] 1.2 In `src/drive.rs`, rename `confirm_remove` and `remove` to `confirm_close` and `close`, and update callers (including the web route); reword the prompt (`Close #{n}?`), the terminal error and the `closed #{n}; it is closed as not planned` message
- [x] 1.3 In `tests/change.rs`, use `fx close` and the new messages

## 2. Docs

- [x] 2.1 `README.md`: the command table row, the `### fx close` section and the `#fx-close` anchor
- [x] 2.2 `CHANGELOG.md`: edit the #119 line to say `fx close`

## 3. Verify

- [x] 3.1 Run `cargo test` and `fx --help`; confirm `remove` is gone and `close` is listed
