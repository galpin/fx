---
name: costs
description: "Generate the cost report for this repository: an HTML page of what each merged change cost by stage, and what they cost together. Use when the person asks what merged or finished changes cost, how much has been spent on the repository, or for a cost report."
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Report what merged changes cost

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

```bash
bash fx.sh costs
```

It writes an HTML page to fx's home folder and opens it in the browser: a row for each merged change with the day it merged, its issue, its cost for Proposal, Build and Review, and its total, then a row of totals. The figures come from the cost comment `fx:merge` posts on each issue. Beside the page it writes `costs.json`, the same rows as plain numbers for other programs, and `fx:merge` rewrites both after each merge.

The script also comments on GitHub. A merged issue with no cost comment gets one when its agents' session records are still on this machine, and the script prints a line for each. Tell the person which issues it commented on. A merged issue with neither a comment nor records is left off the page, and the script says how many.

When no browser can be opened, it prints the page's path instead; give that to the person. It needs `jq`.

When the person asks what the issues in progress have cost so far as JSON, run `bash fx.sh costs --live`. It prints an entry for each issue with a worktree, and opens and posts nothing.
