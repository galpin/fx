## 1. Check

- [ ] 1.1 In `check` in `plugin/scripts/fx.sh`, when `pi` is on PATH, print a `pi:` section with `ok` or `missing` for `@juicesharp/rpiv-ask-user-question` and `pi-herdr-ask-user-bridge` under `~/.pi/agent/npm/node_modules`, each missing line saying what is lost and its `pi install` line, without failing the check
- [ ] 1.2 Add tests to `tests/fx.test.sh`: both installed; both missing (warned, check still passes); no section when `pi` isn't on PATH

## 2. Docs

- [ ] 2.1 Say in the README's pi section that `fx:check` reports both
- [ ] 2.2 Add a line to `CHANGELOG.md` under Unreleased, Added
