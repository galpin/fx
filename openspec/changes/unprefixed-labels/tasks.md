## 1. Labels without the prefix

- [x] 1.1 In `fx.sh`, set, remove and check stage labels by their bare names: `label` removes other labels in `STAGES`, `go` checks `parent` and `needs info` and adds `yolo`, `issues` reads the stage from the stage list.
- [x] 1.2 Make `init` create the twelve labels without the prefix.

## 2. Upgrade in init

- [x] 2.1 Before creating labels, rename each `fx: <name>` to `<name>`, or, when `<name>` exists, move its issues and pull requests onto `<name>` and delete it; print what changed.
- [x] 2.2 Teach the fake `gh` `label edit`, `label delete`, `--label` filtering on `issue list` and `pr list`, and `pr edit`.
- [x] 2.3 Test: a rename, an adoption with an open and a closed issue and a pull request, and a second run that changes nothing.

## 3. Docs and checks

- [x] 3.1 Use the new names in the README, the skills, the sandbox checklist, the tests and the triage evals; add a CHANGELOG line under Changed.
- [x] 3.2 Run the tests, shellcheck and `claude plugin validate` on the plugin and the marketplace.
