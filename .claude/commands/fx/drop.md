---
description: Throw away an issue's change - its agent, worktree, branch and draft pull request
argument-hint: <issue>
allowed-tools: Bash(bash .claude/fx/fx.sh drop:*)
---

Drop the change for issue `$ARGUMENTS`.

1. Look at what would be lost. Find the issue's worktree in `git worktree list`: it is the one on the branch `fx/<issue>-…`. Then:

   ```bash
   git -C <worktree> status --short
   ```

   ```bash
   git -C <worktree> log --oneline HEAD --not --remotes
   ```

   The first shows uncommitted changes, the second commits that were never pushed.

2. Ask before going on, unless the person already said to throw the work away. Invoking `/fx:drop` with nothing else said is not enough when there are uncommitted changes or commits that were never pushed.

3. Run, from the repository root:

   ```bash
   bash .claude/fx/fx.sh drop <issue>
   ```

   It stops the issue's herdr agent, closes its open pull request, deletes the branch on origin and locally, removes the worktree, and takes the `fx:` labels off the issue. The issue itself stays open; closing it is the person's call.

4. Tell the person what it printed.
