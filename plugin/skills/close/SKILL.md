---
name: close
description: "Close a GitHub issue as not planned, once it has no change left. Use when the person asks to close, reject or give up on an issue."
argument-hint: "<issue>"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Close an issue

fx's fixed steps are in its script, run as `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" <action>`. Where `${CLAUDE_PLUGIN_ROOT}` is shown as written rather than filled in, it means this plugin's folder: two levels above this skill's folder. Its errors say what to do next; show them to the person.

Close it only when the person says so:

```bash
bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" close <issue>
```

It closes the issue on GitHub as not planned and takes off its `fx:` labels. It refuses while the issue still has a change, a branch or an agent; that's thrown away with `fx:drop` first, which is the person's call too.
