## Decisions

- Add `url: String` to `gh::Issue` and `url` to `FIELDS`. `gh issue view --json url` is host-correct; nothing is built from the repo name. The field is required, as it is on `Pull`.
- `triage()` ends in one place for all four verdicts, so the link prints right after the `out::done`/`out::waiting` line with `out::detail(&link(&issue))`. `main.rs` asks `Shape it now?` only after `triage()` returns, so the link comes first with no change there.
- `link(issue: &Issue) -> String` returns the line, so a test can check it without capturing stdout. It returns the bare URL, shown dim by `out::detail`.
