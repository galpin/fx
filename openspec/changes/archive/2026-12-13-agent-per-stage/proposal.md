## Why

One agent proposes and builds a change in one session, so both stages run on the same agent and model. People want a strong model to write the plan and a cheaper or faster one to build it, or the other way round (#314).

## What Changes

- Two settings in git config, read like `fx.reviewAgent`: `fx.proposeAgent` names the agent that proposes and `fx.buildAgent` the agent that builds. Each falls back to `fx.agent`, then `claude`. The model is whatever the agent's `fx.agents.<agent>` command names; there is no model setting.
- `fx:go` starts the propose agent when the change will have a proposal, and the build agent when it won't: no `openspec` folder, triage said `spec: no` or `spec: n/a`, or a yolo change.
- `fx:go --agent <name>` names one agent for the whole change, as today, and overrides both settings.
- When the two agents differ, the proposing agent hands over once the person approves: it runs a new step, `fx.sh build <issue>`, which marks the issue `building`, ends the proposing agent and starts the build agent in the same worktree, in a fresh session, with the approved proposal and the issue as its prompt. Outside herdr it prints the command for the person to run.
- When both settings name the same agent, nothing changes: one session proposes, waits for approval and builds.
- `fx:go` on an issue whose proposal is already approved starts the build agent, so a handover that was interrupted is finished by running `fx:go` again.

## Capabilities

### New Capabilities
- `stage-agents`: which agent proposes and which builds a change, and how the change passes from one to the other when the person approves the proposal.

### Modified Capabilities

None.

## Impact

- `plugin/scripts/fx.sh`: `go` picks the agent by stage, a new `build` step, and the prompt's lines for the handover and for an approved proposal.
- `plugin/skills/go/references/change.md` and `plugin/skills/go/SKILL.md`: the handover at approval, and the two settings.
- `tests/fx.test.sh`, `README.md` (settings table and the `fx:go` row), `CHANGELOG.md`, `tests/sandbox/README.md`.
- No new dependency. `fx:review`, `fx:merge`, `fx:drop` and `fx:issues` keep finding the change agent as they do now, because the build agent takes the proposing agent's place.
