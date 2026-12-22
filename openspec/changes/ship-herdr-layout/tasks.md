## 1. Ship the files

- [x] 1.1 Copy `mods/fx-stack/` (main.js, mod.json, five SVGs) from `~/.config/herdr-app` into `plugin/herdr/mods/fx-stack/`; `layouts/fx-focus.json` to `plugin/herdr/layouts/fx.json` with `title` set to `fx`; the `layout:fx-focus` keys into `plugin/herdr/keys.json` as `layout:fx`
- [x] 1.2 `mod.json`: add `"herdr_app": "0.1.21"`; `main.js`: `costDir()` uses the `fx_home` prop, and the cost card shows "update fx" when `costs.json` has `version > 1`
- [x] 1.3 `herdr-app check plugin/herdr/mods/fx-stack` passes

## 2. costs.json version

- [x] 2.1 `write_costs` in `plugin/scripts/cost.sh` writes `"version": 1`; extend the costs.json test

## 3. fx.sh herdr

- [x] 3.1 `herdr` command in `plugin/scripts/fx.sh`: refuse without jq or herdr-app or with an older herdr-app; copy the mod; install the layout by the rules in design.md, exit 3 on an edited layout unless `--replace`; add `fx_home` when `FX_HOME` is set; merge `layout:fx` into `keys.json`; run `herdr-app check`; update `usage`
- [x] 3.2 `tests/fx.test.sh` with a fake `herdr-app`: first install; rerun changes nothing; mod-rewritten layout left alone; upgrade over an unedited layout; edited layout refused, then replaced with `--replace`; other `keys.json` sections unchanged; `fx_home` written when `FX_HOME` is set; old herdr-app refused
- [x] 3.3 A test that runs the real `herdr-app check` on `plugin/herdr/mods/fx-stack` when herdr-app is installed, and skips otherwise

## 4. Skill and docs

- [x] 4.1 `plugin/skills/herdr/SKILL.md`: run `fx.sh herdr`; on exit 3 ask the person, then run it with `--replace`; then tell them to switch to the `fx` layout
- [x] 4.2 `README.md`, `AGENTS.md` layout list, the issue-cost spec's costs.json; one `CHANGELOG.md` line under Unreleased, Added
- [x] 4.3 Run `bash tests/fx.test.sh`, shellcheck, `claude plugin validate ./plugin`; install into the real herdr and check the `fx` layout shows the mod
- [x] 4.4 `fx check` says whether the herdr layout is installed and current; `fx:init` offers `fx:herdr`
- [x] 4.5 The mod's bar links the selected agent's issue and pull request; the title shows the space's square and name; the tab keys step through Mission Control, the agents and the other tabs
