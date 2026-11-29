## 1. Rename

- [ ] 1.1 Name the marketplace `fx` in `.claude-plugin/marketplace.json`, and set `repository` to `https://github.com/galpin/fx` in both plugin manifests.
- [ ] 1.2 In `fx.sh`, make worktrees under `${FX_HOME:-$HOME/.fx}`, and say galpin/fx in its comment on `REQUIRED`.
- [ ] 1.3 Say galpin/fx and `fx@fx` in `README.md`, `AGENTS.md`, `openspec/config.yaml`, `tests/sandbox/README.md` and the `check` and `init` skills.
- [ ] 1.4 Sign triage comments `<sub>fx</sub>`, say fx in the triage references, and drop their "Copied from" lines.
- [ ] 1.5 Add a CHANGELOG line under Changed: reinstall from galpin/fx as `fx@fx`, and merge or drop open changes before upgrading, since worktrees move to `~/.fx`.

## 2. Check

- [ ] 2.1 Add a test that `go` makes the worktree under `~/.fx` and under `FX_HOME` when set, ignoring `FACTORY_HOME`; unset `FX_HOME` in the tests' setup.
- [ ] 2.2 `grep -ri factory` finds nothing outside the CHANGELOG's old entries and `openspec/changes/archive`.
- [ ] 2.3 Run the tests, shellcheck, `claude plugin validate ./plugin` and `claude plugin validate .`.
