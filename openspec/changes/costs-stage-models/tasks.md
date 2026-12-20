## 1. Page

- [ ] 1.1 `costs()` in `plugin/scripts/cost.sh`: each row's stage cells append ` (<models>)` from `map(.model) | unique | join(", ")`, still escaped with `@html`; the totals row's stage cells stay dollars only; remove the Models header, row cell, footer cell and its left-align CSS rule
- [ ] 1.2 `tests/fx.test.sh`: the costs page tests check stage cells name their models sorted, once each, escaped, that an empty stage stays empty, and that the totals row has no models; verify it fails before 1.1 and passes after

## 2. Docs and checks

- [ ] 2.1 README (if it describes the page's columns) and one line in `CHANGELOG.md` under Unreleased, Changed
- [ ] 2.2 Run `bash tests/fx.test.sh` and the shellcheck command from `AGENTS.md`; both pass
