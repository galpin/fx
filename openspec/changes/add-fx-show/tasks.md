## 1. Command

- [ ] 1.1 `src/gh.rs`: `Gh::view` asks for `CLOSED_FIELDS` so `closedAt` is present; `cargo test` still passes.
- [ ] 1.2 `src/show.rs` with `show(ctx, issue)`: header, body, comments in order, through `out`; `Command::Show { issue }` in `src/main.rs` with a help line, dispatched to it.
- [ ] 1.3 `tests/show.rs`: with the fake `gh`, an open issue with comments prints header, body and comments in order; a closed issue reads closed; a missing issue exits non-zero saying so.

## 2. Docs

- [ ] 2.1 `README.md`: `fx show 12` row in the command table and a `### fx show` section; `fx --help` lists it.
- [ ] 2.2 `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, `openspec validate add-fx-show --strict` pass.
