## 1. Close an issue

- [ ] 1.1 `src/gh.rs`: `close`; `examples/fake_gh.rs`: handle `issue close` by marking the issue closed; a test that the issue moves from open to closed.

## 2. CLI and API

- [ ] 2.1 `remove` in `src/drive.rs`: refuse on a live change, clear the queued label, close; `fx remove` in `src/main.rs` confirms first; tests for confirmed, declined, live-change refusal and queued.
- [ ] 2.2 `src/api.rs`: `DELETE /api/issues/{n}`; `tests/ui.rs` covers success and the live-change refusal.

## 3. Page

- [ ] 3.1 `Issues.tsx`, `App.tsx`: Remove with inline confirmation, calling `act(`issues/${n}`, 'DELETE')`; Ladle story; vitest.

## 4. Docs and checks

- [ ] 4.1 README command list mentions `fx remove`; `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `just ui-test`, `just design-check`, `openspec validate remove-issue --strict` pass.
