## Context

The mod rewrites its own layout file as agents come and go: on the nodes it owns (`fx-left`, `fx-right`, `fx-cost-card`, `fx-idle-card`, `fx-board-card`, `fx-detail`) it sets `hidden`, `size`, `background` and `border`, and it fills `fx-detail`'s `children`. So the installed `layouts/fx.json` never equals the shipped one byte for byte, and a symlink into the plugin would dirty it. herdr has no field for a mod's lowest supported version, and a mod can't read fx's environment.

## Decisions

**Telling the person's edits from the mod's.** `fx.sh herdr` compares layouts after removing what the mod rewrites: those four keys on nodes whose `id` starts with `fx-`, and `fx-detail`'s children. It keeps the layout it last installed in `${FX_HOME:-$HOME/.fx}/herdr/fx.json`. Then:
- no `layouts/fx.json`: copy;
- it matches the shipped layout: leave it, so a rerun doesn't reset what the mod set;
- it matches the last installed one: replace it (an upgrade);
- otherwise, including a first install over today's hand-made `fx.json`: refuse with exit 3 and a message saying the person changed it. The skill asks them and, if they agree, runs `fx.sh herdr --replace`.

The alternative, a hash of the installed file, fails on the first mod rewrite.

**keys.json.** `jq '.["layout:fx"] = $shipped["layout:fx"]'`, written only when it changes. herdr treats any edit as the person's file from then on, so new default shortcuts stop arriving on herdr upgrades; that is the cost of merging and the issue asks for it. A missing `keys.json` gets only the section. The command needs `jq` and says how to install it.

**FX_HOME.** When `FX_HOME` is set, the installed layout's `fx-top` block gets `"fx_home": "<FX_HOME>"` in its props, and `costDir()` uses `props().fx_home ?? home() + "/.fx"`. Only `fx-top` loads costs. Unset, nothing is written, so a space on another machine still finds that machine's home. The comparison above is made on the layout with that prop applied.

**Lowest herdr-app.** `mod.json` gets `"herdr_app": "0.1.21"`, the version it was built on; herdr ignores fields it doesn't know (checked with `herdr-app check`). `fx.sh herdr` compares it with `herdr-app --version` and refuses an older one, saying to update herdr.

**costs.json version.** `write_costs` adds `"version": 1`. The mod, on reading `version > 1`, shows "update fx" in place of the cost card's figures.

**Where herdr lives.** `${HERDR_APP_HOME:-$HOME/.config/herdr-app}`, as herdr names it; the tests point it at a temporary folder.

## Risks

- A person who resized an `fx-` node by hand is told nothing: the comparison ignores sizes, and an upgrade resets them. The mod sets those sizes itself, so this is rare.
- `herdr-app check` needs herdr installed; without it `fx.sh herdr` refuses, since herdr isn't there to use the layout.
