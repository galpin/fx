## Context

`bot::run` takes a `Job` with an issue number and uses it for the transcript path, the attempt counter and the cost record. The setup has no issue. `Stage::Init` and the `setting up` verb already exist.

## Decisions

- **Issue `0` stands for the setup.** The verifier runs through `bot::run` unchanged, with `issue: 0` and `Stage::Init`. Attempts and costs land under `0`; no `Started` event is ever written, so `log::live` never sees a change and `fx issues` is unaffected. Rejected: making `issue` optional, which touches every caller for one.
- **A new report, `Checks`**, returned by the verifier's first run: `setup` (string, may be empty) and `checks` as an ordered list of `{name, command, found}`. `check()` rejects an empty list, a blank name or command, and a duplicate name. A new brief `briefs/verifier-init.md` asks for it, read-only, run in the person's checkout.
- **The checks run in a clean worktree** at `<project dir>/worktrees/setup`, created from the current branch, with `setup` run first, using `drive::shell`. The same worktree is reused for the `fx/setup` branch: after the checks pass, `git checkout -b fx/setup` there. A leftover worktree or branch from an earlier run is removed first, as `drive::start` does for changes.
- **Failure handling.** A failing check is shown with the tail of its output; `out::choose("...", ["fix", "drop"])`. Fix: the person edits the command (`out::ask`), and the checks run again from that one. Drop: it leaves the list. A dropped or fixed list still goes to confirmation.
- **Confirm or edit** (`out::choose` yes / edit): edit takes the setup and each check as one line of text through `out::ask`; blank keeps it, `-` drops it. This reuses the prompts the issue names rather than opening `$EDITOR`.
- **What is missing is derived from the repository**, not stored: no `openspec/` directory, any factory label absent from `gh label list`, no `.factory/settings.jsonc` or one without checks, no `verify` setting. Nothing a person turns down is remembered, so the next run offers it again; only the verify skill is optional, so refusing it ends init without error.
- **Labels** are created straight away on GitHub with `Gh::create_label` (every `Phase` label, `NEEDS_YOU`, every `Kind` label), outside the worktree. Colours are fixed constants in `init.rs`.
- **OpenSpec** is `openspec init` run in the setup worktree, so it lands in the commit. **The verify skill** is a second verifier run in the setup worktree (not read-only) with the `create-verification-skill` skill, writing to `.claude/skills/verify/`; `verify` is set to that path in the settings file.
- **Land.** `merge.rs` keeps the rebase, check and archive steps in `Steps::land` and moves the rest (ancestor check, `commit-tree` on the branch's tree with the base as parent, fast-forward the checkout or `update-ref`) into `land_commit(root, worktree, base, old, message, retry) -> Result<String>`. `retry` is the command to name in errors: `fx merge 12` or `fx init`. `fx init` commits the worktree with `drive::commit`, then calls it; the message carries no `Fixes` line. On `later`, the worktree and branch stay; the next `fx init` removes them and starts over.
- **Settings file.** Written as JSONC with `setup`, `checks` (an ordered object) and `verify`. Existing keys in the file are kept.
- **Dead code.** Remove the attribute and its comment, build, and delete each item the compiler then reports unused, with its tests, except what `init` now uses.

## Risks

- Issue `0` is a convention. `log::records` and any per-issue listing must tolerate it; a test appends an attempt under `0` and checks `live` is false.
- Writing the settings file must not drop keys a person already has in it.
