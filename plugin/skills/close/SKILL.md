---
name: close
description: "Close a GitHub issue as not planned, once it has no change left. Use when the person asks to close, reject or give up on an issue."
argument-hint: "<issue>"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Close an issue

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

Close it only when the person says so:

```bash
bash fx.sh close <issue>
```

It closes the issue on GitHub as not planned and takes off its `fx:` labels. It refuses while the issue still has a change, a branch or an agent; that's thrown away with `fx:drop` first, which is the person's call too.
