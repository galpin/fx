## 1. Record the estimate

- [x] 1.1 In `src/log.rs`, add the `Estimate` type with its method constant, and an optional `estimate` field with a serde default on `Event::Proposed`. Add tests: an old `shaped` and `proposed` line without the field loads as not recorded, and both estimate states round-trip.
- [x] 1.2 In `src/change.rs`, add `estimate` to `Change`, fold it from the event, and update the `proposed()` test helper.
- [x] 1.3 In `src/drive.rs`, make `estimate()` return an `Estimate`, call it before appending the event, and put it on the event. Make `show_estimate()` print from the change and print nothing when not recorded. Add tests for recording a range, recording no estimate, and printing the recorded value after more changes merge.

## 2. Docs

- [x] 2.1 In `docs/concepts.md`, fix the Cost section: the cost ledger holds attempts only, and the estimate is on the `proposed` event. Check the sample at the cost ledger and the open question near the end for the same claim.
- [x] 2.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
