---
description: Start work on GitHub issues, each in its own worktree with a Claude Code agent in a new herdr tab
argument-hint: <issue> [issue...]
allowed-tools: Bash(bash .claude/fx/fx.sh go:*)
---

Start each issue in `$ARGUMENTS` by running, from the repository root:

```bash
bash .claude/fx/fx.sh go <issue>
```

The script reads the issue, makes its worktree and branch where fx keeps them, starts `claude` there as a herdr-core terminal in a new tab of this repository's herdr space, with the issue as its first prompt, and labels the issue `fx: building`. Run again on an issue that has a worktree, it starts a new agent there that carries on from the commits; on one whose agent is still running, it says so and does nothing.

Tell the person what it printed for each issue, in a line or two. Don't work on the issues yourself, and don't send anything to the agents.

## When it stops

- **Exit 3, no herdr space set.** Find this repository's space id, then save it and run go again:
  1. `hc get` with no argument describes the terminal you are in. If its labels include `herdr.space=<id>`, that is the id.
  2. Otherwise `herdr-app ls` lists the spaces with their folders. Take the one whose folder is this repository's root.
  3. If neither gives it, ask the person.

  ```bash
  git config fx.herdrSpace <id>
  ```

- **Any other failure.** Show the person the error. Each one says what to do next.
