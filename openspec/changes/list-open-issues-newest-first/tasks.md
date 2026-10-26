## 1. Shared open-issue order

- [x] 1.1 Add `issues::open(ctx)` returning open issues by number descending, with a test that a needs-you #2, a running #3 and a rest #9 come back as #9, #3, #2
- [x] 1.2 Make `open_rows` and the API's `list` use it and drop their `(standing, number)` sorts; keep `standing` on rows and in the JSON
- [x] 1.3 Test through `fx issues` and the API that standing no longer changes an issue's place

## 2. The page's queue

- [x] 2.1 Add a queue sort by number ascending in `ui/src/lib/issues.ts` and use it for `queued` in `App.tsx`, with a vitest case that the first queued issue is the lowest number
- [x] 2.2 `just ui-test` and `just design-check` pass

## 3. Docs

- [x] 3.1 Update the `fx issues` section of `README.md` to say open issues are listed newest first, with each one's standing shown
- [x] 3.2 `cargo test`, `cargo clippy -- -D warnings` and `cargo fmt` pass
