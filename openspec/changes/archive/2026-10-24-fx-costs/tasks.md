## 1. Command

- [x] 1.1 Add `src/costs.rs` with `show(ctx)`: read `ctx.log.costs()`, stable-sort by `at`, print the header, then for each issue in number order one aligned line per attempt sized to the longest model followed by a bold total line, and finally the bold project total line; print `No costs recorded` when empty.
- [x] 1.2 Add the `Costs` subcommand to `src/main.rs` with a doc comment for `--help`, and dispatch it to `costs::show`.

## 2. Tests

- [x] 2.1 In `tests/foundation.rs`, seed a ledger with attempts for two projects, out of order, and an estimate line; assert only this project's attempts print, newest last, the total is their sum, and no escape codes appear.
- [x] 2.2 Assert an empty ledger prints that there are no costs and exits `0`.
- [x] 2.3 Assert `fx --help` lists `costs`.
- [x] 2.4 Assert each issue's total prints directly under that issue's attempts, with the project total last.
- [x] 2.5 Assert a model name longer than the header prints whole.

## 3. Docs

- [x] 3.1 Add the `fx costs` row to the README command table and an `fx costs` section after `fx path`.
- [x] 3.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
