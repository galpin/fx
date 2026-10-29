## Decisions

- **Shared loop.** Move `answer_questions` from `src/main.rs` to `src/triage.rs` and add `triage::settle(ctx, issue)`: triage, then while the verdict is needs info and `!out::unattended()`, ask, post `answers_comment`, and triage again; stop on later. `triage_one` calls it when it may ask; `drive::go` calls it in place of `triage::triage`.
- **Opt-in flag.** `drive::go` gains `ask: bool`. Only the single-issue branch of `go_all` passes true. The multi-issue threads and `fx ui` pass false, so they never prompt. Without a terminal, `out::pick`/`out::ask` already return nothing, which reads as later.
- **Unchanged otherwise.** Triage's decisions, wording and `fx triage`'s own "Start it now?" are untouched; after `settle` returns ready, `go` carries on to start the change.
