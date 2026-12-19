## Context

`go` in `fx.sh` decides on a proposal in one condition: `openspec` folder, not yolo, triage's `spec: yes`, no `yolo` label. That decision also picks the propose or build agent (#314). `change.md` step 2 repeats the decision for the agent; step 3 builds.

## Goals / Non-Goals

**Goals:** a mode chosen by flag or `fx.mode`, poteto mode skipping the proposal in both `fx.sh` and `change.md`, today's behaviour with no mode chosen.

**Non-Goals:** triage recommending a mode, approval in poteto mode, syncing specs from a poteto change, changing the reviewer.

## Decisions

- **One variable, `mode`, resolved in `go`:** flag, then the branch's remembered mode, then `fx.mode`, then empty. Empty keeps today's folder rule. `openspec` without the folder dies with `run openspec init to set OpenSpec up, or pick poteto mode`. `poteto` adds `-z $poteto` to the proposal condition, so stage-agents' build-agent rule follows for free.
- **Remember a flag's mode in `git config branch.<branch>.fxMode`.** Yolo uses a GitHub label so restarts keep it; a mode needs the same, or a restart of a poteto change in an OpenSpec repository would start proposing. Branch config needs no new label or `fx:init` change and goes away with the branch when `fx:drop` or `fx:merge` deletes it. Alternative considered: a `poteto` label, visible on GitHub but one more label to create and keep in step.
- **The prompt only says the change is in poteto mode and points to "Poteto mode" in `change.md`.** The rules live in `change.md`, beside the other steps, so every agent reads them in one place.
- **`change.md` overrides poteto-mode in plain words**, listing its conflicting rules: authority before pushes and pull requests, the playbooks' "Opening a PR", and waiting for confirmation. Its subagent fan-out and `architect`/`arena` are left to its own judgement; they cost more but the person chose the mode.
- **Codex and pi find the skill by path,** as `reviewing.md` finds `comment-sicko.md`: `find ~/.claude/plugins ~/.codex ~/.pi -path '*pstack*/skills/poteto-mode/SKILL.md'`.
- **`fx:check` shows `poteto-mode` when `fx.mode` is `poteto`,** mirroring how OpenSpec rows depend on the folder. A per-issue `--poteto` without the skill is caught by the agent, which can't find it and says so.

## Risks / Trade-offs

- Branch config is local to this clone: a restart from another clone falls back to `fx.mode`. Acceptable; fx's worktrees live in one clone.
- poteto-mode's text can change under fx. `change.md` names the rules it overrides by what they say, not by step number, so a renumbered playbook still reads right.
