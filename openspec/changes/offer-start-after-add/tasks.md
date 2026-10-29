## 1. Offer after add

- [x] 1.1 In `src/main.rs`, extract the ready-and-ask-and-`drive::go` step from `triage_one` into a helper; call it from `triage_one` and from `add_one` with `single`
- [x] 1.2 In `tests/triage.rs`, change `add_one_idea_asks_posts_one_comment_and_triages_again` to expect `Start it now?`, and add tests for yes (carries on as `go`), no (stays ready), and a one-idea add that is ready straight away; keep the two-idea and `--all` assertions

## 2. Docs

- [x] 2.1 Update `README.md` (the `fx add` section) and add an Added entry to `CHANGELOG.md` citing #123
- [x] 2.2 Run `cargo test` and `openspec validate offer-start-after-add --strict`
