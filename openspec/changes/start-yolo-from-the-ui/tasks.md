## 1. Server

- [ ] 1.1 Add `POST /api/issues/:n/yolo` in `src/api.rs`: refuse a live or parent issue, then `driver.run(n, |ctx| drive::go(ctx, n, false, true, false))`.
- [ ] 1.2 Add `yolo` to the issue rows in `list` and the run rows, read from the current change's `Started` event.
- [ ] 1.3 Add a yolo `started` line to `tests/fixtures/events.jsonl`, and API tests in `tests/ui.rs` for start, refusal on a live issue, refusal on a parent, and `yolo` on both row types.

## 2. Page

- [ ] 2.1 Add `yolo` to the `Issue` and `Run` types and fixtures (a yolo issue and run in `ui/src/lib/fixtures.ts`), and make `describe` in `ui/src/lib/events.ts` say "started (yolo)", with a unit test.
- [ ] 2.2 Add a `Yolo` chip and show it in Issues (rows and reader), Running, the agent panel and the workspace header.
- [ ] 2.3 Add the Yolo button in the Issues reader beside Triage, wired through `write` to the yolo route; add a component test and a Ladle story state.

## 3. Finish

- [ ] 3.1 Add the `CHANGELOG.md` line under Added, ending `(#205)`, and run `just design-check`, `just ui-test`, `cargo test`, `cargo clippy -- -D warnings`.
