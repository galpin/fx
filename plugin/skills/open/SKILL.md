---
name: open
description: "Open a GitHub issue in the browser, by number, or the issue of the worktree you are in. Use when the person asks to open, show or see an issue on GitHub."
argument-hint: "[issue]"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Open an issue

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

Open the issue the person named, or with no number the one whose worktree you are in:

```bash
bash fx.sh open [issue]
```

When no browser can be opened, as in some remote shells, it prints the issue's address instead; give that to the person.
