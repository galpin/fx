## Why

`fx init` can throw away the verifier's finished work, rerun bots it already ran, commit files it should not, recolour the person's labels and nag about things they declined. Issue #4 lists ten such bugs, found in review of 97db294, and some simplifications in the same code.

## What Changes

- A failed or postponed landing keeps the worktree and `fx/setup`; a rerun that finds `refs/heads/fx/setup` goes straight to landing it, running no bot.
- `fx init` refuses to start when `.factory` has uncommitted changes, and when the repository has no commit yet, saying what to do.
- The setup commit stages only `.factory/settings.jsonc`, `openspec/` and, when accepted, `.claude/skills/verify`.
- Whether to land is decided from what was accepted, so a failed skill run alone lands nothing.
- Labels match ignoring case, and an existing label is never recreated or recoloured.
- `"verify": null` in the settings means the verify skill was declined: it is not offered again, and init says "factory is set up" when nothing else is missing.
- Only an explicit yes accepts the checks; edited checks run again in the clean worktree before init goes on.
- An empty answer for the setup command removes the `setup` key.
- Simplify: `agent_starts` reuses the model loop in `bot.rs`; `Accepted` holds `setup` and `checks` as two fields; `Check` is replaced by `reports::Found` (or a shared type without `found`); the lock-retry sleep loop in `project.rs` is replaced by fixing the race or making that test serial; five restating comments are deleted; the two "run `fx init` again and say yes" errors say what was skipped and how to do it by hand.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `init`: failure and rerun behaviour, what is committed, label matching, declined verify, confirmation of checks, preconditions.

## Impact

- `src/init.rs`, `src/bot.rs` (extract the model loop), `src/project.rs` (test only), `src/drive.rs` (a path-limited commit used by init; `fx merge` and other callers of `drive::commit` keep `git add -A`).
- `tests/init.rs`: a test per bug.
- `openspec/specs/init/spec.md` via the delta.
