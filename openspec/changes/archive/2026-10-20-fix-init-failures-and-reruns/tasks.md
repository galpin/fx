## 1. Preconditions and keeping work

- [x] 1.1 Refuse an unborn `HEAD` and uncommitted changes under `.factory` at the start of `fx init`; tests in `tests/init.rs` for both
- [x] 1.2 Stop `Worktree::get` removing an existing `fx/setup`; on rerun with `refs/heads/fx/setup`, go straight to `land` with no bot run; test that "later" then a rerun runs no finder or skill bot
- [x] 1.3 Replace the bool from `setup` with `Landed`/`Kept`/`Discarded`; keep worktree and branch when landing fails or waits once committed; test a blocked fast-forward keeps `fx/setup` and a rerun lands it

## 2. What gets committed

- [x] 2.1 Add a path-limited commit to `drive.rs`; stage only settings, `openspec/` and `.claude/skills/verify` (when accepted); test stray setup output is not committed
- [x] 2.2 Land only when something was accepted; test a failed skill run lands nothing

## 3. Labels, verify, checks, setup

- [x] 3.1 Match labels ignoring case and never recolour; test with a `Bug` label
- [x] 3.2 Treat `"verify": null` as declined, write it on decline, print "factory is set up"; test a "no" rerun
- [x] 3.3 Accept checks only on yes; rerun `run_checks` after an edit; tests for end of input and an edit that fails
- [x] 3.4 Remove `setup` on an empty value; unit test in `init.rs` and a `tests/init.rs` test with `-`

## 4. Simplify

- [x] 4.1 Extract the model loop from `bot::run` and use it in `agent_starts`
- [x] 4.2 Split `Accepted.setup_and_checks`; drop `Check` for `reports::Found`
- [x] 4.3 Fix the lock race in `project.rs` and remove the sleep loop
- [x] 4.4 Delete the five restating comments; reword the two refusal errors to say what was skipped and the manual command
- [x] 4.5 Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`
