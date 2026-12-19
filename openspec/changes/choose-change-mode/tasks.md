## 1. fx.sh

- [ ] 1.1 Parse `--openspec` and `--poteto` for `go` (usage error with both, or on `review`), and add them to the usage line
- [ ] 1.2 In `go`, resolve the mode (flag, `branch.<branch>.fxMode`, `fx.mode`), fail on an unknown `fx.mode` and on OpenSpec mode without an `openspec` folder, and skip the proposal in poteto mode
- [ ] 1.3 Save a flag's mode to `branch.<branch>.fxMode` once the branch exists
- [ ] 1.4 Add the poteto-mode line to the change agent's prompt
- [ ] 1.5 List `poteto-mode pstack` in `check` when `fx.mode` is `poteto`
- [ ] 1.6 Tests in `tests/fx.test.sh` for each new branch: flag, setting, flag over setting, restart keeps mode, unknown setting, both flags, OpenSpec without folder, poteto starts the build agent, check row

## 2. Instructions and docs

- [ ] 2.1 `change.md`: a "Poteto mode" section replacing steps 2 and 3, with fx's overrides, and step 2 sending poteto mode there
- [ ] 2.2 `go/SKILL.md`: the flags, `fx.mode` and the argument hint
- [ ] 2.3 README: the `fx:go` row and `fx.mode` in the settings table
- [ ] 2.4 CHANGELOG: one line under Unreleased, Added

## 3. Check

- [ ] 3.1 Run the tests and shellcheck, and `claude plugin validate ./plugin`
- [ ] 3.2 Try `--poteto` end to end in a sandbox repository
