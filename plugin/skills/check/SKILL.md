---
name: check
description: "Check whether Claude Code, Codex and pi have the skills fx needs, and whether the tools fx runs are installed. Use when the person asks what fx needs or whether it is set up."
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Check what fx needs

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

```bash
bash fx.sh check
```

Show the person its output in Markdown, its skills as a Markdown table. For anything missing, give them the install line from galpin/factory's README.
