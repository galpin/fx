## Decisions

Move the offer (`verdict.state == Ready`, `out::choose("Start it now?", ["yes","no"]) == Some('y')`, then `drive::go(ctx, issue, false, false, false)`) out of `triage_one` into a helper that takes the verdict, the issue and the `offer` flag. `triage_one` and `add_one` both call it, so the prompt and the `go` arguments live in one place. `add_one` keeps the `single` flag it already has as `offer`.

`out::choose` returns `None` when `can_ask()` is false (no terminal, or asking disabled), so the no-terminal case needs no extra check. `triage::settle` returns the final verdict, so an idea that becomes ready after answers is offered too.

A failed `fx go` in `add_one` surfaces as that idea's error, as it does for `fx triage`.
