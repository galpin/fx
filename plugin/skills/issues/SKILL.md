---
name: issues
description: "List this repository's open GitHub issues with their fx stage, the state of each issue's agent in herdr or of its change in git and GitHub, and what needs the person. Use when the person asks what is open, where things stand or what needs them."
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *), Bash(hc read *)
---

# List issues

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

```bash
bash fx.sh issues
```

It prints every open issue, newest first, with its kind and `fx:` stage, a column on its change, what it has cost, and the next step. The column on its change depends on where this runs:

- **AGENT, inside herdr:** the state of the issue's agent (blocked, working, done, idle, exited, or running when herdr reports no status).
- **CHANGE, anywhere else:** where its change stands, such as `worktree, 3 commits`, `draft PR #52` or `PR #53`.

**COST** is what the issue's agents have spent so far, in US dollars at API prices and in tokens, such as `$4.12 1.3M`. It is read from the session records Claude Code, Codex and pi keep for the issue's worktree, so it is empty for an issue with no worktree, and without `jq`. `>$4.12` means a model with no known price is left out, and `?` that none of the models has one.

Show the person the table as a Markdown table. Under it, list what needs them, most urgent first:

1. **Blocked agents,** in the AGENT column. Read the end of each one's screen with `hc read <terminal> --lines 40` and say in one line what it is waiting for. The line under the table names each agent's terminal, such as `#47 t4b`.
2. **Agents that are done or idle,** with what each says it did, read the same way, or, in the CHANGE column, **pull requests** waiting for them.
3. **Everything else whose next step starts with `needs you`.**

Leave out what needs nothing from them. Don't start, stop or message any agent.
