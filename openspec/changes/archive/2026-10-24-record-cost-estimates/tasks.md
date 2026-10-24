## 1. Ledger reader ignores estimate lines

- [x] 1.1 In `src/log.rs`, add the estimate line type and read the ledger as an untagged enum so `costs()` returns only attempts. Test: a ledger with an estimate line between attempts gives the same `costs()` as without it.

## 2. Record the estimate

- [x] 2.1 Add `estimate: Option<(f64, f64)>` to `Event::Proposed` with a serde default; fix its construction and matches in `src/drive.rs` and `src/change.rs`.
- [x] 2.2 Add a `Log` method that appends the `Proposed` event and, when it has an estimate, the estimate line. Test in `src/log.rs`: with and without an estimate.
- [x] 2.3 In `propose()` in `src/drive.rs`, compute `estimate()` and use the new method.

## 3. Prove the totals

- [x] 3.1 In `tests/change.rs`: with five merged changes, proposing writes one estimate line, and `spent` and the next estimate are unchanged. With fewer than five, proposing writes none. A revision adds a second line.
- [x] 3.2 Check that `fx issues` COST is unchanged with an estimate line present.

## 4. Docs

- [x] 4.1 In `docs/concepts.md` (Cost), show the estimate line and its fields; in `docs/concepts.md` change "Proposing adds one more line" if it no longer fits.
- [x] 4.2 Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
