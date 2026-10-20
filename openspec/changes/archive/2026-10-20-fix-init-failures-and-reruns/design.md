## Context

`init()` calls `setup()` and removes the worktree and `fx/setup` unless it returned `Ok(true)`. `Worktree::get` always removes a leftover `fx/setup` before adding it. `Missing::find` reads the checkout's settings layer. All in `src/init.rs`.

## Decisions

- **Resume.** After the environment check, if `refs/heads/fx/setup` exists, skip `Missing` and the bots and go to `land`, using the existing worktree (re-added with `git worktree add` without `-b` if only the branch remains). `Worktree::get` stops removing a branch it did not make in this run. "Later", a rebase failure and a `land_commit` failure all leave worktree and branch in place; the errors say to rerun `fx init`.
- **Cleanup rule.** `init()` removes the worktree and branch only when the setup was never committed (error or nothing accepted/changed) or after a successful land. `setup` returns an enum (`Landed`, `Kept`, `Discarded`) instead of a bool.
- **Land only when accepted.** Replace `if !worktree.made` with a check that `accepted` has checks or verify, or that openspec was initialised in the worktree. A failed skill run with nothing else accepted returns `Discarded`.
- **Stage list.** Add `commit_paths(dir, message, paths)` in `drive.rs` (`git add -A -- <paths>` for existing paths). init passes `.factory/settings.jsonc`, `openspec`, and `.claude/skills/verify` only when `accepted.verify`. Unstaged leftovers die with the worktree.
- **Clean `.factory`.** At the start, `git status --porcelain -- .factory` non-empty is an error telling the person to commit it first. This makes the checkout's settings equal to `HEAD`'s, so `write_settings` and `Missing` agree. Unborn `HEAD` (`rev-parse --verify HEAD` fails) errors with "make a first commit, then run `fx init`", checked before anything else touches git.
- **Labels.** Compare with `eq_ignore_ascii_case`. Creation uses `gh label create` without `--force` only for labels absent ignoring case, so no existing label is recoloured. The fake `gh` in `examples/fake_gh.rs` needs to model case-insensitive existing labels if it does not already; the test asserts the person's `Bug` is untouched.
- **Declined verify.** `Missing::of` treats `verify` as missing only when the key is absent. An explicit `null` is declined. Declining at the prompt writes `"verify": null` into the settings when something else is being committed; if nothing else is, init prints "factory is set up" and exits `0` without a commit. (Assumption: a lone decline is not worth a commit; the nag is avoided only once a commit holds `null`. If the person wants it remembered on its own, they can write `null` themselves.)
- **Yes is explicit.** `Use these?` accepts only `Some('y')`; `edit` edits; anything else (Ctrl-D, `None`) bails with a message that nothing was written. After an edit, `run_checks` runs again on the edited checks with the same fix/drop prompt, using the edited setup command in the worktree.
- **Empty setup.** `write_settings` removes an existing `setup` key when the accepted setup is empty.
- **Model loop.** Extract from `bot::run` a helper that walks `settings.tiers.models(tier)`, parses `agent/model`, and collects `Unavailable` failures; `bot::run` and `agent_starts` both call it. `agent_starts` supplies `converse` with a trivial prompt.
- **`Accepted`.** Fields `setup: Option<String>`, `checks: Option<Vec<..>>`, `verify: bool`. Use `reports::Found` for checks (its `found` is ignored on write) rather than the duplicate `Check`.
- **project.rs.** The test's race is a lock fd inherited by a child forked by a parallel test. Make fds close-on-exec if they are not, otherwise mark the test serial; remove the sleep loop.
- **Errors.** The OpenSpec and label refusals name what was skipped and the manual command (`openspec init`, `gh label create` for the missing names).

## Risks

- Reusing a kept `fx/setup` whose base has moved: the existing rebase step handles it and errors with the branch kept.
- Resume skips the bots, so a stale branch from an older run lands as is; the person sees the `Merge?` prompt and the commit message first.
