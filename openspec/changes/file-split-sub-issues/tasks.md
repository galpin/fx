## 1. Log

- [x] 1.1 Add `Event::Split { sub_issues }` and `Event::SubFiled { title, number }` to `src/log.rs`, with a round-trip test.
- [x] 1.2 In `src/drive.rs`, append `Split` with the proposer's sub-issues before `discard()`.

## 2. Filing

- [x] 2.1 In `src/gh.rs`, add a `gh api` helper and `link_sub_issue(parent, child)` that reads the child's id and posts it to the parent's sub-issues endpoint; fake both in `tests/examples/fake_gh.rs`.
- [x] 2.2 Add `split::file(ctx, issue)`: find the latest split, skip titles already `SubFiled`, create each with `covers` + `Split from #N`, link it (warn on failure), log `SubFiled`. Test: all linked, link failing, re-run, no split verdict.

## 3. Commands

- [x] 3.1 Add `fx split <n>` in `src/main.rs`.
- [x] 3.2 Ask `File N sub-issues? [y]es / [n]o` (no listed first) after a `split` verdict in `triage_one` for one issue, and after the proposer's split at `fx go`.

## 4. Docs

- [x] 4.1 Update `docs/concepts.md` (writes list and Split section), `README.md` (triage table, proposer split paragraph, command table, an `fx split` section), `roles/triager.md`, and add a CHANGELOG line under Added `(#60)`.
- [x] 4.2 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt`, then the pre-commit review skills.
