## 1. Issues beside the agents

- [ ] 1.1 `refreshIssues()`: fetch while the space has agents
- [ ] 1.2 `sync()`: with agents, show `fx-idle-card` sized to its rows up to 240 px, hidden when there are no issues; with none, let it fill as today; the rows' count is part of the key
- [ ] 1.3 `herdr-app check plugin/herdr/mods/fx-stack` passes; try it in herdr with an agent running and more issues than fit

## 2. Docs and checks

- [ ] 2.1 `CHANGELOG.md`: a line under Unreleased, Changed
- [ ] 2.2 `bash tests/fx.test.sh` and `claude plugin validate ./plugin` pass
