## 1. Ordering

- [ ] 1.1 Add a shared newest-first ordering in `src/issues.rs` and use it in `open_rows`, `closed_rows` and `untriaged` (drop the standing sort key and the `closed_at` sort)
- [ ] 1.2 Use it in `list` in `src/api.rs`, keeping the `standing` field on each row

## 2. Tests

- [ ] 2.1 Update tests that assert the old open, closed, `triage --all` and API orders, and add a mixed-standing case
- [ ] 2.2 Run `cargo test` and `openspec validate list-issues-newest-first --strict`
