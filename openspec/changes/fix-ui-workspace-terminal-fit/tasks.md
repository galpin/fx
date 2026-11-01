## 1. Fit

- [ ] 1.1 `Terminal.tsx`: move the host's padding to a wrapper and fill it with the host, as in the design. `App.tsx`: `h-screen` to `h-dvh`. `Workspace.test.tsx` and `App.test.tsx` still pass.

## 2. Checks

- [ ] 2.1 In Safari and Chrome, open a Workspace, run `just install` or `seq 1 200` in the Terminal tab, and confirm the last row sits above the window edge; do the same in the Ctrl+` modal. Report it if Safari is not at hand.
- [ ] 2.2 `just ui-test`, `just design-check`, `openspec validate fix-ui-workspace-terminal-fit --strict`. Add a `Fixed` line to `CHANGELOG.md` ending `(#167)`.
