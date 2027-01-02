## 1. Record the script

- [x] 1.1 In `fx.sh herdr`, write `fx` (this script's native path) and, when set, `fx_home` into the props of the `fx-top` and `fx-stack-sync` blocks; cover it with tests in `tests/fx.test.sh`.

## 2. Fetch issues without costs.json

- [x] 2.1 In the fx-stack mod, split the origin lookup out of `costDir` so it gives `owner/name`, and have `refreshIssues` use it for the repository and the installed `fx` path in a local space, reading `costs.json` only for a remote space or a layout without `fx`; verify with `herdr-app check plugin/herdr/mods/fx-stack`.
- [x] 2.2 Add a Fixed line to `CHANGELOG.md`, run the tests and shellcheck, and check in a fresh herdr space with no `costs.json` that the list loads and links to the right repository.
