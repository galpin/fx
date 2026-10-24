## 1. Command

- [x] 1.1 Add `src/costs.rs` with `show(ctx)`: read `ctx.log.costs()`, stable-sort by `at`, print the header, one aligned line per attempt, and the total line; print `No costs recorded` when empty.
- [x] 1.2 Add the `Costs` subcommand to `src/main.rs` with a doc comment for `--help`, and dispatch it to `costs::show`.

## 2. Tests

- [ ] 2.1 In `tests/foundation.rs`, seed a ledger with attempts for two projects, out of order, and an estimate line; assert only this project's attempts print, newest last, the total is their sum, and no escape codes appear.
- [ ] 2.2 Assert an empty ledger prints that there are no costs and exits `0`.
- [ ] 2.3 Assert `fx --help` lists `costs`.

## 3. Docs

- [ ] 3.1 Add the `fx costs` row to the README command table and an `fx costs` section after `fx path`.
- [ ] 3.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
