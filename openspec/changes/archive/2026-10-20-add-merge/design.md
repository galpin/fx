## Decisions

- **Ported from the prototype:** `git commit-tree` on the base's tip with the worktree's tree, then `git merge --ff-only` when the person's checkout is on the base, or `git update-ref` with the old value otherwise. Either fails rather than overwrite someone's work.
- **The proposal is archived first,** with `openspec archive <name> -y` in the worktree, so it lands in the same commit.
- **A rebase conflict** leaves the worktree mid-rebase and runs a builder fix step with `fix-merge-conflicts`, told to finish with `git rebase --continue`. A second failure goes to the lead.
- **Editing the message** opens `$EDITOR` on it; factory checks the header again.
- **`fx merge` drives the change** like `fx build`, but only from a ready change. The merge prompt, a failed check after the rebase and its fixes all reuse the same loop.
- **The checks run again after the rebase;** verify does not, in the MVP.
