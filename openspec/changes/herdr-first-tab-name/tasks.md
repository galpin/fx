## 1. Title bar

- [ ] 1.1 `plugin/herdr/mods/fx-stack/main.js`: in `mission()`, show the first tab with `tabChip()` before the person's tabs, and drop `p_title()` and the fixed title
- [ ] 1.2 `plugin/herdr/layouts/fx.json`: `fx-top`'s `title` prop becomes `true`
- [ ] 1.3 The Triage and Go tooltip names the first tab by its Herdr name
- [ ] 1.4 `herdr-app check plugin/herdr/mods/fx-stack` passes; try it in herdr: select and rename the first tab

## 2. Docs and checks

- [ ] 2.1 `README.md`: the `fx:herdr` row no longer says the tabs show next to Mission Control
- [ ] 2.2 `CHANGELOG.md`: a line under Unreleased, Changed
- [ ] 2.3 `bash tests/fx.test.sh` and `claude plugin validate ./plugin` pass
