---
name: init
description: "Set fx up in this repository: create the GitHub labels fx marks each issue's stage with, then check that the skills and tools fx needs are installed. Use when the person asks to set up or initialise fx here."
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Set up fx here

fx's fixed steps are in its script, run as `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" <action>`. Where `${CLAUDE_PLUGIN_ROOT}` is shown as written rather than filled in, it means this plugin's folder: two levels above this skill's folder. Its errors say what to do next; show them to the person.

Create the labels fx uses that the repository lacks on GitHub, then check what else fx needs:

```bash
bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" init
```

```bash
bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" check
```

Show the person both outputs as they are. For anything `check` reports missing, give them the install line from the README in galpin/factory's `plugin/` folder.
