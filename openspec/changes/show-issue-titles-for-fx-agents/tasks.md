## 1. Label the terminal

- [x] 1.1 In `fx.sh`, have `go` pass the issue's title to `start_agent`, which adds `--label fx.title=<title>` to `hc run`; verify with a test in `tests/fx.test.sh` that the fake `hc` receives the label.

## 2. Show the label

- [x] 2.1 In the fx-stack mod, have `titleOf` prefer the live change agent's `fx.title` label over its terminal title; verify with `herdr-app check plugin/herdr/mods/fx-stack`.
- [x] 2.2 Add a Fixed line to `CHANGELOG.md`, and run the tests and shellcheck.
