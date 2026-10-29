## 1. Ask after add

- [x] 1.1 `src/main.rs`: pull the answer-and-retriage loop out of `triage_one` into a function both it and `add_one` call; `add_all` passes whether it was given exactly one idea. `Start it now?` stays in `triage_one` only.
- [x] 1.2 `tests/triage.rs`: `fx add` with one idea asks, posts one comment and triages again; later posts nothing; several ideas and no terminal ask nothing.

## 2. Spec

- [x] 2.1 `cargo test`, `cargo clippy -- -D warnings` and `openspec validate answer-needs-info-after-add --strict` pass.
