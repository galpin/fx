## 1. Keep init local

- [x] 1.1 Move `land_commit` from `src/merge.rs` to `src/init.rs` unchanged; `cargo test` (init tests) stays green

## 2. A fake pull request

- [x] 2.1 `examples/fake_gh.rs`: `pr list`, `pr create`, `pr view`, `pr merge --squash --subject --body` (squash the branch onto the bare origin's base), plus env switches to refuse the merge and to leave it open
- [x] 2.2 `tests/sandbox/mod.rs`: give `origin` a bare repository via `url.<bare>.insteadOf`, with the fake `gh` told where it is

## 3. Land through a pull request

- [x] 3.1 `src/gh.rs`: find the pull request for a branch, open one, merge it, with errors that say what to do
- [x] 3.2 `src/merge.rs`: fetch and rebase onto `origin/<base>`; after the archive commit push with `--force-with-lease`, reuse or open the pull request, merge it; record `Event::Merged` with GitHub's commit only when merged; drop the checked-out-elsewhere guard and the `land_commit` call
- [x] 3.3 Not merged (refused, still open, closed): print the address and next step, leave the change ready to merge
- [x] 3.4 After recording: best-effort local base catch-up and remote branch delete; update `finish`'s message (no "push when you're ready")

## 4. Tests

- [x] 4.1 Update `tests/change.rs`: merge opens and merges a pull request, one commit ending `Fixes #12` on the bare origin, label `fx: merged`; local base catches up with the checkout on it and elsewhere
- [x] 4.2 New cases: refused merge leaves the change ready and a rerun merges; a pull request already open or merged is reused; `gh` signed out; a commit that reached origin's base meanwhile survives

## 5. Docs

- [x] 5.1 `README.md` (steps at lines 35, 272-273, 302) and `docs/concepts.md` (lines 88, 331, 341, 356, rule 2 at 545): describe the pull-request flow and that only a change's branch is pushed
- [x] 5.2 `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`

## 6. Draft pull request from shaping on

- [x] 6.1 `examples/fake_gh.rs`: `pr create --draft`, `pr ready`, and a merge that refuses a draft
- [x] 6.2 `src/gh.rs`, `src/log.rs`, `src/change.rs`: `isDraft`, `ready_pull`, `Event::PullOpened`, `Change::pull`
- [x] 6.3 `src/merge.rs`, `src/drive.rs`: push after each step and open the draft once shaped; print its address after shaping and at approval, the checkpoint and `Merge?`; mark ready on yes
- [x] 6.4 `tests/change.rs`: draft opened and logged, branch current after each step, ready then merged, a draft that cannot be opened does not stop the change
- [x] 6.5 `README.md`, `docs/concepts.md`, merge spec and design describe the draft
- [x] 6.7 Draft until `Merge?`: `ready_pull(pull, ready)`, `mark_pull`, a `revise` choice at `Merge?`, fake `pr ready --undo`, tests, `README.md`, spec
- [x] 6.6 Every stop that waits on the person prints `pull request: <url>` just before it asks: spec requirement, the lead's question in `src/drive.rs`, a test, `README.md`
