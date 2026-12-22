## 1. costs.json

- [x] 1.1 `plugin/scripts/cost.sh`: move the page writing out of `costs()` into `write_costs`, which also writes `costs.json` (shape in design.md) through a temporary file
- [x] 1.2 `merge()` in `plugin/scripts/fx.sh`: after `record_cost`, list the merged issues and call `write_costs`, ignoring failures and printing nothing
- [x] 1.3 `tests/fx.test.sh`: `fx costs` writes `costs.json` with a row per page row and the same figures, including an unpriced stage; `fx merge` leaves `costs.json` with the merged issue

## 2. --live

- [x] 2.1 `cost.sh` and the `costs` command in `fx.sh`: `fx costs --live` prints each worktree's cost so far as JSON, `[]` without `jq`; update `usage`
- [x] 2.2 `tests/fx.test.sh`: `--live` prints an entry for an issue with sessions and none for one without

## 3. Docs and checks

- [x] 3.1 `plugin/skills/costs/SKILL.md` and `README.md` mention `costs.json` and `--live`; one line in `CHANGELOG.md` under Unreleased, Added
- [x] 3.2 Run `bash tests/fx.test.sh` and the shellcheck command from `AGENTS.md`; both pass
