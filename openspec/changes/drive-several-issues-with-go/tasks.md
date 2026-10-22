## 1. Labelled output and serialised prompts

- [ ] 1.1 In `src/out.rs`, add a thread-local issue label with `with_issue(n, f)`; make `step`, `detail`, `done`, `waiting`, `failed` and `heading` prefix every line with `#N ` when it is set. Test that a multi-line text is prefixed on each line and an unset label leaves output unchanged.
- [ ] 1.2 In `src/out.rs`, hold a process-wide lock across `choose` and `ask` from question to answer, and put the label before the question. Test the prefixed question text.

## 2. Several issues from `fx go`

- [ ] 2.1 In `src/main.rs`, change `Go` to take `issues: Vec<u64>` (at least one), drop duplicates, and update the help text.
- [ ] 2.2 Add `go_all`: one issue calls `drive::go` as today; several run on scoped threads, each inside `out::with_issue`, with a panic turned into that issue's failure. Make `Ctx` `Sync` if the compiler needs it.
- [ ] 2.3 Fold the results: print `out::failed` for each failure, return the interrupted error if interrupted, else an error naming how many failed, else `Ok`. Test the fold for the three outcomes.

## 3. Check

- [ ] 3.1 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
- [ ] 3.2 Update `README.md` and `docs/concepts.md` where they describe `fx go` taking one issue.
