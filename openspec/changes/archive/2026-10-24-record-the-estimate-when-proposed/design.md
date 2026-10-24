## Context

`estimate()` in `src/drive.rs` reads the log on every call, and `show_estimate()` calls it at approval. The `proposed` event is appended in the proposal step, before approval, and carries no estimate. The cost ledger is read by several callers that sum `usd` per issue, so an estimate line there would have to be skipped by all of them.

## Decisions

**The estimate goes on the `proposed` event, not in the ledger.** The ledger stays one line per attempt and keeps its format. The cost is that estimate and actual sit in two files. Both are keyed by project and issue, so a later join is simple.

**Two states, plus absent.** The event gets `estimate: Option<Estimate>` with `#[serde(default)]`. `None` means an old event that never recorded one. `Some` is always a recorded outcome:

```rust
#[serde(tag = "kind", rename_all = "snake_case")]
enum Estimate {
    Range { low: f64, high: f64, method: String },
    Unavailable { method: String },
}
```

`Unavailable` is the recorded "no estimate yet". It names the method that had too little history, so a later method can be told apart. Alternative: a bare `Option<(f64, f64)>` on the event. It cannot tell "none yet" from "not recorded", which is what the issue asks for.

**Compute once, print what was recorded.** `estimate()` returns an `Estimate` and the proposal step puts it on the event. `Change` folds it from the event, and `show_estimate()` prints from the change instead of recomputing. Approval can happen days after proposing, so recomputing would show a different range from the recorded one. A revision appends a new `proposed` event with a fresh estimate, and the fold keeps the last.

**Method name is a constant,** `median of last 10 merged`, so a second method can be added later.

**An old event prints no estimate line.** Printing a freshly computed value would hide the fact that nothing was recorded.
