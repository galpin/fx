## 1. Server

- [x] 1.1 `src/gh.rs`: `author` and `createdAt` in the issue fields, `Serialize` on `Issue`, `Comment`, `Author`, `Label`, `Issue::kind`, `Gh::edit_title`; `examples/fake_gh.rs` fills `author` and `createdAt`; `cargo test` passes.
- [x] 1.2 `src/api.rs` with `handle`: `/api/project`, `GET /api/issues` (ordered by `issues::standing`), `POST` and `DELETE /api/issues/:n/queue`; `src/ui.rs` dispatches `/api/*` to it and maps `None` to 404 and `Err` to a JSON error.
- [x] 1.3 `tests/ui.rs`: the issues route returns the standings in `fx issues` order; queue adds the label; unqueue on a live change errors and leaves the labels.

## 2. Page

- [x] 2.1 `api()` takes a method and a body and raises the server's message; `useIssues` holds the list, refetches on write, focus and a minute's timer, and keeps the last error.
- [x] 2.2 `Issues.tsx`: backlog, reader, queue section; `Label.tsx` with the tones; `Markdown.tsx` with `marked` and `dompurify`; the states Queue, Remove from queue, Running with Open in Agents, Merged.
- [x] 2.3 Keys `j`, `k`, `q` in the keymap; the error line under the header.

## 3. Checks

- [x] 3.1 `just ui`, commit `ui/dist`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `openspec validate add-ui-issues --strict` pass.
- [x] 3.2 Run the design-language check on changed files and fix every error.
- [x] 3.3 Compare against the prototype states listed under Fidelity, in Latte and Mocha.
- [x] 3.4 Verify reduced motion and keyboard access.
