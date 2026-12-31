## 1. Plain spaces

- [x] 1.1 `plugin/herdr/mods/fx-stack/main.js`: `isPlain(space)` from `shared("fxPlain")`, and the fx switch in `mission()` that toggles it for the shown space
- [x] 1.2 `mission()`: in a plain space, a chip for every tab and no Mission Control title or zoom button
- [x] 1.3 `sync()`: in a plain space, hide `fx-right`, show `fx-left`, ignore zoom; the plain flag is part of its key
- [x] 1.4 `render()`'s tab redirect and the `tabnext`/`tabprev`/`zoom` commands: plain spaces get `tab.next`/`tab.prev` and no zoom
- [x] 1.5 `refreshCost()` and `refreshIssues()`: skip plain spaces
- [ ] 1.6 `herdr-app check plugin/herdr/mods/fx-stack` passes; try it in herdr: turn a space plain, switch spaces, restart

## 2. Docs and checks

- [x] 2.1 `README.md`: the switch in the `fx:herdr` row
- [x] 2.2 `CHANGELOG.md`: a line under Unreleased, Added
- [x] 2.3 `bash tests/fx.test.sh` and `claude plugin validate ./plugin` pass
