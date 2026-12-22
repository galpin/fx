## 1. fx issues --json

- [x] 1.1 `plugin/scripts/fx.sh`: `issues --json` prints the rows as a JSON array through `jq`, and fails saying to install `jq` without it; accept the flag in the argument check and `usage`
- [x] 1.2 `tests/fx.test.sh`: `fx issues --json` prints an object per open issue with the next step `fx issues` prints and `needs_you`; `bash tests/fx.test.sh issues` passes

## 2. The idle card

- [x] 2.1 `plugin/herdr/mods/fx-stack/main.js`: the idle block refreshes `fx issues --json` on first draw and every 60 s while the shown space has no agents, and draws the issues grouped by stage with their next steps, falling back to the moon; a click opens the issue on GitHub. `herdr-app check plugin/herdr/mods/fx-stack` passes
- [x] 2.2 Triage and Go buttons on rows whose next step is `fx:triage` or `fx:go`, sending the skill to Mission Control's agent with `hc send`; none when Mission Control runs no agent. `herdr-app check` passes
- [ ] 2.3 Try it in herdr: a space with no agents shows its issues, a click opens one, and starting an agent brings back the board

## 3. Docs and checks

- [ ] 3.1 `README.md`, the issues skill where it lists flags, and a line in `CHANGELOG.md` under Unreleased, Added
- [ ] 3.2 `bash tests/fx.test.sh` and the shellcheck command from `AGENTS.md` pass
