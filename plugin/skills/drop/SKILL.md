---
name: drop
description: "Throw away an issue's change: its agent, worktree, branch and draft pull request. Use when the person asks to drop, abandon or throw away an issue's work."
argument-hint: "[issue]"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Drop a change

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

When the person names no issue, drop the one whose worktree you are in, if you are in one: its branch is `fx/<issue>-…`. Otherwise ask which.

Dropping throws work away, so look first. Find the issue's worktree in `git worktree list`, the one on the branch `fx/<issue>-…`, and check for uncommitted changes and for commits that were never pushed:

```bash
git -C <worktree> status --short
```

```bash
git -C <worktree> log --oneline HEAD --not --remotes
```

If there are either, show them and ask before going on, unless the person already said to throw that work away. Then run it with the issue's number, or with none from inside its worktree:

```bash
bash fx.sh drop [issue]
```

It closes the issue's open pull request, deletes its branch on origin, takes the `fx:` labels off the issue, then stops the issue's agent and removes its worktree and local branch. The issue stays open; closing it is the person's call. Tell them what it printed.

If you are the issue's own agent, say what will happen before you run it. Inside herdr, stopping you is the last step: the session ends and the rest finishes after you. Elsewhere, nothing stops you: it removes the worktree you are in, and the person should close this session afterwards. On Windows it can't remove the folder you are in, so it says to run `fx:drop` again from the main checkout once this session is closed; pass that on.
