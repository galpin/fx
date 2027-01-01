## 1. Plain spaces

- [x] 1.1 `plugin/herdr/mods/fx-stack/main.js`: `isPlain(space)` from `shared("fxPlain")`, and the fx switch in `mission()` that toggles it for the shown space
- [x] 1.2 `mission()`: in a plain space, no Mission Control title or zoom button
- [x] 1.3 `sync()`: in a plain space, hide `fx-right`, show `fx-left`, ignore zoom; the plain flag is part of its key
- [x] 1.4 `render()`'s tab redirect and the `tabnext`/`tabprev`/`zoom` commands: plain spaces get `tab.next`/`tab.prev` and no zoom
- [x] 1.5 `refreshCost()` and `refreshIssues()`: skip plain spaces
- [x] 1.6 `herdr-app check plugin/herdr/mods/fx-stack` passes; try it in herdr: turn a space plain, switch spaces, restart

## 2. Tab bar

- [x] 2.1 `plugin/herdr/layouts/fx.json`: an `fx-tabs` block above `main`, hidden by default
- [x] 2.2 `main.js`: the tab bar lists Mission Control and the person's tabs, or every tab in a plain space; `sync()` hides it when there are none; the title bar's chips go
- [x] 2.3 Try it in herdr: a new tab shows in the bar

## 3. Docs and checks

- [x] 3.1 `README.md`: the switch in the `fx:herdr` row
- [x] 3.2 `CHANGELOG.md`: a line under Unreleased, Added
- [x] 3.3 `bash tests/fx.test.sh` and `claude plugin validate ./plugin` pass
