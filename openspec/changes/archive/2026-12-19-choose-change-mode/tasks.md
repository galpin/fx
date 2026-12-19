## 1. fx.sh

- [x] 1.1 Parse `--openspec` and `--poteto` for `go` (usage error with both, or on `review`), and add them to the usage line
- [x] 1.2 In `go`, resolve the mode (flag, `branch.<branch>.fxMode`, `fx.mode`), fail on an unknown `fx.mode` and on OpenSpec mode without an `openspec` folder, and skip the proposal in poteto mode
- [x] 1.3 Save a flag's mode to `branch.<branch>.fxMode` once the branch exists
- [x] 1.4 Add the poteto-mode line to the change agent's prompt
- [x] 1.5 List `poteto-mode pstack` in `check` when `fx.mode` is `poteto`
- [x] 1.6 Tests in `tests/fx.test.sh` for each new branch: flag, setting, flag over setting, restart keeps mode, unknown setting, both flags, OpenSpec without folder, poteto starts the build agent, check row

## 2. Instructions and docs

- [x] 2.1 `change.md`: a "Poteto mode" section replacing steps 2 and 3, with fx's overrides, and step 2 sending poteto mode there
- [x] 2.2 `go/SKILL.md`: the flags, `fx.mode` and the argument hint
- [x] 2.3 README: the `fx:go` row and `fx.mode` in the settings table
- [x] 2.4 CHANGELOG: one line under Unreleased, Added

## 3. Check

- [x] 3.1 Run the tests and shellcheck, and `claude plugin validate ./plugin`
- [x] 3.2 Try `--poteto` end to end in a sandbox repository. Done on macOS, outside herdr, in a private `fx-sandbox-325` with `fx.launcher print`. `--openspec` without an `openspec` folder refused with the `openspec init` message. After `openspec init`, `--poteto` on a `spec: yes` feature started a headless Claude Code agent. It took poteto-mode's feature playbook, wrote no proposal, asked for no approval, pushed, opened the draft pull request ending `Fixes #2` itself, and ran `fx.sh review`, which printed the reviewer's command. `fx.mode poteto` started another issue in poteto mode, and `fx:check` listed `poteto-mode` only while it was set
