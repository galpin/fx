---
name: check
description: "Check whether Claude Code and Codex have the skills fx needs, and whether the tools fx runs are installed. Use when the person asks what fx needs or whether it is set up."
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Check what fx needs

fx's fixed steps are in its script, run as `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" <action>`. Where `${CLAUDE_PLUGIN_ROOT}` is shown as written rather than filled in, it means this plugin's folder: two levels above this skill's folder. Its errors say what to do next; show them to the person.

```bash
bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" check
```

Show the person its output as it is. For anything missing, give them the install line from the README in galpin/factory's `plugin/` folder.
