## 1. Page

- [x] 1.1 `costs()` in `plugin/scripts/cost.sh`: a Models header after Total, each row's models from `[.cost[].model] | unique | join(", ") | @html`, an empty last cell in the totals row, and the column left-aligned; verify with `bash tests/fx.test.sh costs`
- [x] 1.2 `tests/fx.test.sh`: the costs page test checks a row's models are sorted, each once, escaped, and that the totals row ends with an empty cell; verify it fails before 1.1 and passes after

## 2. Docs and checks

- [x] 2.1 README (if it lists the page's columns) and one line in `CHANGELOG.md` under Unreleased, Changed
- [x] 2.2 Run `bash tests/fx.test.sh` and the shellcheck command from `AGENTS.md`; both pass
