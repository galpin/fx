## Why

Today the `openspec` folder alone decides how a change is planned: a proposal and the person's approval in an OpenSpec repository, building straight from the issue elsewhere. The person wants to choose, per issue or per repository, between OpenSpec and pstack's poteto mode, whose own engineering workflow picks a playbook for the issue and builds without an approval step (#325). It supersedes #272 and #273.

## What Changes

- `fx:go <issue> --openspec` and `fx:go <issue> --poteto` choose the mode for that issue. `git config fx.mode openspec|poteto` sets the repository's default. The flag wins over the setting. Passing both flags is a usage error.
- With neither, fx behaves as today: OpenSpec with an `openspec` folder, building from the issue without one.
- OpenSpec mode, chosen by flag or setting, in a repository without an `openspec` folder fails, and the error says how to set OpenSpec up (`openspec init`). An `fx.mode` with any other value fails and says which values it takes.
- fx remembers the mode a flag chose for the issue's branch, so running `fx:go` on the issue again, after its agent closed, keeps that mode.
- In poteto mode, fx starts the build agent, writes no proposal and waits for no approval, whatever triage's `spec:` line says. The change agent's first prompt says it is in poteto mode.
- `change.md` gets a poteto-mode section: follow pstack's `poteto-mode` skill in place of steps 2 and 3, with fx's rules winning where they differ (don't wait for confirmation; push the branch and open the draft pull request without asking; fx's step 5 in place of the playbook's "Opening a PR"; ask for `fx:review` and follow fx's review loop). Steps 4 (tidy), 5 and "After a review" apply as they are. It says where Codex and pi find the skill, which have no `/pstack:` command.
- `fx:check` lists `poteto-mode` when `fx.mode` is `poteto`, as it lists the OpenSpec skills only with an `openspec` folder.
- OpenSpec mode is unchanged: proposal, approval, build. `--yolo` stays as it is.

## Capabilities

### New Capabilities
- `change-mode`: how the person chooses OpenSpec or poteto mode for a change, and what the change agent does in poteto mode.

### Modified Capabilities
- `openspec-optional`: the folder no longer alone decides; it decides only when no mode is chosen, and OpenSpec mode needs the folder.
- `stage-agents`: a change in poteto mode has no proposal, so it starts with the build agent.

## Impact

- `plugin/scripts/fx.sh`: `go`'s argument loop, the mode decision beside the proposal decision, the prompt's poteto line, the branch's remembered mode, `check`'s skill list, and the usage line.
- `plugin/skills/go/references/change.md`, `plugin/skills/go/SKILL.md`.
- `tests/fx.test.sh`, `README.md` (`fx:go` row and settings table), `CHANGELOG.md`.
- No new dependency for fx; poteto mode needs the pstack plugin, which fx already asks people to install.
- Out of scope: triage recommending a mode, an approval step in poteto mode, and updating `openspec/specs/` from a poteto-mode change.
