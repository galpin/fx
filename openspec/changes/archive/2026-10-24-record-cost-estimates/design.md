## Context

`Log::costs()` parses every line of `costs.jsonl` as a `Cost` and fails on a line it cannot parse. `spent`, the `fx issues` COST column, `estimate()` and the UI sum `usd` over its result. An estimate line has none of an attempt's fields, so it must not reach those readers as a `Cost`.

## Decisions

- **A separate line shape.** `{"at":…,"project":…,"issue":…,"estimate":{"low":…,"high":…}}`. It has no `usd`, so nothing can add it up by mistake. `jq` reads it next to attempt lines by selecting on `has("estimate")`.
- **One reader change.** The private ledger line type is an untagged enum of the estimate line and `Cost`; the estimate variant needs the `estimate` key, which attempt lines lack. `costs()` returns only `Cost`s, so no caller changes. A new `estimates()` is not added, since nothing reads them yet.
- **Rebuildable.** `Event::Proposed` gains `estimate: Option<(f64, f64)>`, defaulting to `None`, so old events load. The ledger line is derived from it.
- **Written with the event.** A `Log` method appends the `Proposed` event and then the estimate line, like `end_attempt`, so they cannot disagree. `propose()` in `src/drive.rs` computes `estimate()` just before and passes it.
- **Each proposal adds a line.** A revised proposal appends a new `Proposed`, so it adds a new line, the ledger matching the event log. The newest line for an issue is the estimate in force. Proposals that fail validation never reach `Proposed` and add none.

## Risks

- An older `fx` fails on a ledger with estimate lines. Accepted: the ledger is shared by one person's installs, and the error names the line.
