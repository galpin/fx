## 1. Share the land code

- [x] 1.1 In `src/merge.rs`, extract the ancestor check, `commit-tree`, and fast-forward or `update-ref` into `land_commit(root, worktree, base, old, message, retry)`; `Steps::land` calls it with `fx merge <n>` as `retry`. Existing merge tests still pass.

## 2. The verifier's checks report

- [x] 2.1 Add `reports::Checks` (`setup`, ordered `checks` of `name`, `command`, `found`) in `src/report.rs` with `Report` validation (non-empty, no blank or duplicate names), and a test of each rejection.
- [x] 2.2 Add `briefs/verifier-init.md`: read-only, the files to read, the report format.

## 3. `fx init`

- [x] 3.1 New `src/init.rs`, wired to `Command::Init` in `src/main.rs`: the environment checks (step 1) with reason and fix for each, using `Gh::signed_in`, a start of the first available model, and `origin`.
- [x] 3.2 Propose checks with `bot::run` (issue `0`, `Stage::Init`, read-only); create the `fx/setup` worktree; run setup and checks with `drive::shell`; the fix/drop loop; the confirm/edit prompt. Test the loop and the edit parsing with scripted answers.
- [x] 3.3 Work out what is missing (OpenSpec, labels via `gh label list`, settings, `verify`); ask for each; create labels with `Gh::create_label`; run `openspec init` in the worktree; a refusal stops with its reason. Test the missing-set logic.
- [x] 3.4 Offer the verify skill: a second, writable verifier run with `create-verification-skill` into `.claude/skills/verify/`, set `verify`, and say what is lost without it.
- [x] 3.5 Write `.factory/settings.jsonc` keeping existing keys; commit with `drive::commit`; ask `Merge? [y]es / [l]ater`; land as `chore: set up factory` through `land_commit` with `fx init` as `retry`; remove the worktree and branch. Print that everything is set up when nothing is missing. Test the written file and the second-run message, and that no change event is logged.

## 4. Clean up

- [x] 4.1 Remove `#![allow(dead_code)]` and its comment from `src/main.rs`, then delete every item the compiler reports unused, with its tests.
- [x] 4.2 Update the README's `fx init` step 7 and Getting started paragraph: the setup is a single commit, not a change.
- [x] 4.3 `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, and `openspec validate add-init --strict`.
