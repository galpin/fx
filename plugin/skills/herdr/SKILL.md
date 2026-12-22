---
name: herdr
description: "Install or upgrade fx's herdr layout: Mission Control, the cost card, the agent list and the selected agent, with its fx-stack mod and keys. Use when the person asks to install, set up, update or upgrade fx's herdr layout or mod."
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Install fx's herdr layout

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person.

```bash
bash fx.sh herdr install
```

It copies the `fx` layout and the `fx-stack` mod into herdr's folder, adds the layout's keys to herdr's `keys.json` without changing the person's other keys, and checks that herdr can load the mod. Run it again after updating fx to upgrade them.

If it exits with status 3, the person has changed the `fx` layout installed in herdr. Ask them whether to replace it with fx's layout, which loses their changes. Only if they say yes:

```bash
bash fx.sh herdr install --replace
```

When it's done, tell the person to switch herdr to the `fx` layout. If they had an older `fx-focus` layout, they can delete `layouts/fx-focus.json` and the `layout:fx-focus` section of `keys.json` in herdr's folder.
