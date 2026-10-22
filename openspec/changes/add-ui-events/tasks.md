## 1. Server

- [x] 1.1 `src/ui.rs`: handle each request on a scoped thread; the loop and the threads stop on `out::interrupted()`; the existing server tests pass.
- [x] 1.2 `GET /api/events`: a `Read` body that sends the last fifty project records, then tails `events.jsonl` by byte offset every 300ms, sending whole matching lines as `data:` and `: ping` after fifteen idle seconds.
- [x] 1.3 `tests/ui.rs`: open the stream, append a record for this project and one for another, and read back only the first, after the history.

## 2. Page

- [x] 2.1 `useEvents`: an `EventSource` with the token, the last fifty events, the unseen count, and a debounced issues refetch.
- [x] 2.2 `Activity.tsx`: the pane with its entries and copy table; the header toggle with the badge; key `A`; docked at 340px, overlay below 1100px, width animated with the spatial step.

## 3. Checks

- [x] 3.1 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-events --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.4 Verify reduced motion and keyboard access.
