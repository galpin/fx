---
name: open-issue
description: "Open a GitHub issue in the browser, by number, or the issue of the worktree you are in. Use when the person asks to open, show or see an issue on GitHub."
argument-hint: "[issue]"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Open an issue

fx's fixed steps are in its script, run as `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" <action>`. Where `${CLAUDE_PLUGIN_ROOT}` is shown as written rather than filled in, it means this plugin's folder: two levels above this skill's folder. Its errors say what to do next; show them to the person.

Open the issue the person named, or with no number the one whose worktree you are in:

```bash
bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" open-issue [issue]
```

When no browser can be opened, as in some remote shells, it prints the issue's address instead; give that to the person.
