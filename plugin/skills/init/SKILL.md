---
name: init
description: "Set fx up in this repository: create the GitHub labels fx marks each issue's stage with, then check that the skills and tools fx needs are installed. Use when the person asks to set up or initialise fx here."
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Set up fx here

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

Create the labels fx uses that the repository lacks on GitHub, then check what else fx needs. `init` first renames labels an earlier fx named `fx: <name>`, or, where `<name>` exists, moves their issues onto it and deletes them:

```bash
bash fx.sh init
```

```bash
bash fx.sh check
```

Show the person both outputs in Markdown, the skills `check` lists as a Markdown table. For anything `check` reports missing, give them the install line from galpin/fx's README. If `check` says the herdr layout is not installed or differs from this fx, ask the person whether to install it, and if they agree, follow fx's `herdr` skill.
