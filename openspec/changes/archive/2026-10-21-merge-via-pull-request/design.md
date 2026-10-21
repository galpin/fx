## Context

`Steps::land` rebases the worktree onto the local base tip, runs checks, archives the proposal, then `land_commit` makes one squashed commit with `commit-tree` and moves the base with `merge --ff-only` or `update-ref`. `land_commit` is shared with `fx init`, which must stay local.

## Decisions

**Squash merge, by factory, right after the existing confirmation.** The person already answers `Merge?`; a second confirmation on GitHub would make the answer mean nothing. `gh pr merge --squash --subject <first line> --body <rest, ending Fixes #n>` keeps one commit per change with the scribe's (possibly edited) message. Rejected: leaving the merge to a person on GitHub (the change stays `ready to merge` with no signal back to factory), and merge or rebase methods (break one-commit-per-change).

**The base is `origin/<base>`.** `land` runs `git fetch origin <base>` and rebases onto the fetched tip. Everything after, including the "nothing is undone" guarantee, is measured against that commit. Unpushed commits on the local base do not ride along; this is the price of the pull request being against GitHub's base. The "base checked out elsewhere" guard goes, since the local base is no longer the landing target.

**Order inside `land`:** fetch, rebase (builder resolves conflicts, as today), checks, archive commit, push, open the pull request, merge it. Review, checks and conflict resolution are untouched and still run before anything leaves the machine.

**A draft pull request from shaping on.** After each step of a shaped change, `publish` pushes the branch with `--force-with-lease` and, the first time, opens a draft pull request (`gh pr create --draft`) titled with the issue and described by the shaper's summary. Its address is logged as `Event::PullOpened`, which `fold` carries as `Change::pull`, so the proposal, checkpoint and `Merge?` prompts can print it. It stays a draft while the bots work. When the change reaches `Merge?` (the moment the issue is labelled `fx: ready to merge`), factory marks it ready (`gh pr ready`) before printing the address and asking; `revise` at `Merge?` turns it back into a draft (`gh pr ready --undo`) until the change reaches `Merge?` again. On yes, `land` merges it as before, marking it ready first only if it is somehow a draft; with no pull request (a `--yolo` change, or GitHub was out of reach) it opens one then. Publishing never fails a step: errors are printed and the next step tries again. Not closed on drop: a dropped change leaves its draft open on GitHub, and a new change for the same issue reuses it.

**Push** is `git push --force-with-lease origin <branch>`; the branch is factory's own `fx/<n>-...`, and a rerun after a rebase must replace the earlier push.

**Rerun is idempotent, keyed on the branch.** `gh pr list --head <branch> --state all --json number,state,url,mergeCommit` decides the step: no pull request, open one; an open one, reuse it (fixing the push first if the branch moved); a merged one, skip to recording it. This replaces today's "base already holds my tree" resume check. If the pull request is closed unmerged, stop and say so rather than opening a second.

**Recording.** After `gh pr merge` returns, factory reads the pull request again; only `state == MERGED` logs `Event::Merged { commit: mergeCommit.oid }`, removes the worktree and sets the label. Any other state (queued by a merge queue, waiting on required reviews or checks) stops with the pull request URL and "run `fx merge <n>` again once it has merged"; the change stays ready to merge. No `--auto`: it would leave factory unable to say whether the change merged.

**Errors say what to do.** Wrap the `gh`/`git` failures with context: push rejected or no access → check `origin` and permissions; `gh` signed out → `gh auth login`; merge refused (branch protection) → the URL, satisfy the rule or merge it on GitHub, then rerun.

**Local base afterwards, best effort.** After recording, `git fetch origin <base>` then, when the person's checkout is on the base, `git merge --ff-only FETCH_HEAD`, otherwise `git fetch origin <base>:<base>`. Both refuse rather than overwrite edits or diverged history; a failure prints a one-line note (the merge has happened) and does not fail the command. The remote `fx/` branch is deleted with `git push origin --delete`, also best effort.

**`land_commit` moves to `src/init.rs`** with its fast-forward and `update-ref` logic unchanged, so init keeps landing locally and never pushes. The init spec's phrase "the way `fx merge` lands a change" is reworded, since it stops being true.

**Testing.** `examples/fake_gh.rs` gains `pr list|create|view|merge`, stored beside the issues. The sandbox gives `origin` a local bare repository and points the fake GitHub URL at it with a `url.<bare>.insteadOf` git config; the fake `pr merge` squashes the branch tree onto the bare repo's base with the given subject and body. Failure switches (an env var each, like `FAKE_GH_SIGNED_OUT`) cover a refused merge and a pull request left open.

## Risks

- A person with unpushed commits on the base sees them left out of the change. The merge spec says the base is the remote's.
- Branch protection requiring reviews will always stop here; that is the intended hand-off to a person on GitHub.
