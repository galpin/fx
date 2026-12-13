## Context

`go` in `plugin/scripts/fx.sh` picks one agent and starts it once with the role `change`. `change.md` has that agent propose, stop for approval in its own session, run `fx.sh stage <issue> building`, then build. Everything else finds the change agent by its labels in herdr (`agent_of <issue> change`), and `ready_to_start` only starts an agent in place of a finished terminal. See proposal.md for why.

## Goals / Non-Goals

**Goals:**
- One place decides which agent a stage gets: `go`.
- The handover reuses `go`, so the build agent gets the same worktree, terminal name, labels and checks as any change agent.

**Non-Goals:**
- A setting for the model, flags on `fx:go` for each stage, or switching model inside a session (the issue rules these out).
- Changing how `fx:merge` prices a change. It already splits cost into proposal and build at the approval's label event, and reads each agent's own session records.

## Decisions

**`go` decides the stage, then the agent.** `go` starts the propose agent when all of these hold, and the build agent otherwise:

- the repository has an `openspec` folder at its root;
- it isn't a yolo change: no `--yolo`, and the issue has no `yolo` label;
- the latest fx comment on the issue has no `spec: no` or `spec: n/a` line (an issue with no triage comment gets a proposal, as `change.md` already says);
- the proposal isn't approved yet: the branch adds no `openspec/changes/<name>/proposal.md`, or the issue is labelled `proposed`.

The agent is `--agent`, else `fx.proposeAgent` or `fx.buildAgent`, else `fx.agent`, else `claude`. The spec line comes from the `gh issue view` call `go` already makes, with `comments` added to it. The alternative, starting the propose agent every time and letting it hand over at once when there is nothing to propose, would start an expensive model to do nothing.

**`--agent` names one agent for the whole change.** It is what the flag means today, and it needs no state: `go` puts no handover in the prompt, so the session proposes and builds. Per-stage flags are out of scope.

**The handover is in the first prompt, not in state.** When `go` starts a propose agent whose build agent differs, the prompt gains a line: on approval, run `bash fx.sh build <issue>` in place of `stage <issue> building`, and stop. `change.md` says to follow that line when the first message has one. Nothing is stored in git config or in the worktree, and a change started before this one keeps working.

**`fx.sh build <issue>` is label, end, `go`.** It labels the issue `building`, which is also the approval `fx:merge` prices from. Then:

- In herdr, with a live change agent for the issue: detached from that terminal, as `remove_change` already does with `nohup`, it kills the terminal, waits until `hc rm` removes it, and runs `fx.sh go <issue>` from the main checkout. `HC_TERMINAL_ID` is set to the old terminal's `fx.from`, so `fx:merge` still tells the session that first ran `fx:go`.
- Otherwise it runs `fx.sh go <issue>` itself, which prints the command for the person.

`go` then sees an approved proposal, picks the build agent, and starts it under the usual terminal name. Ending the old terminal first is what frees that name and leaves one change agent for `agent_of` to find. Starting the build agent first was considered: it can't have the name while the old terminal lives, and for a moment the issue has two change agents.

**The build agent's prompt.** When `go` starts an agent on an approved proposal, the prompt says the person approved it, to go straight to building, and holds each `proposal.md` the branch adds, with its path. The rest of the change (design, tasks, spec deltas) is in the worktree beside it, where `openspec-apply-change` reads it.

## Risks / Trade-offs

- [The detached step dies between ending the old agent and starting the new one] → the issue is labelled `building` with no agent. `fx:issues` shows that, and `fx:go <issue>` starts the build agent, by the same rule.
- [The detached `go` has nowhere to print] → its output goes to `fx-build.log` in the worktree's git folder, and `build` says so before it ends the session.
- [`go` on an approved change now puts the proposal in the prompt even with one agent for both stages] → it is true and helps a restarted agent; the prompt grows by one file.
- [A proposal committed while the label is still `building`, in the moment before the agent marks it `proposed`] → `go` in that moment would start the build agent on an unapproved proposal. Its prompt would say approved. The window is one command wide and needs the agent to die in it; accepted.
- [`fx.buildAgent` changed between `fx:go` and approval] → the prompt names no agent, only the `build` step, so the setting at approval wins. If by then both resolve to the same agent, a fresh session of it still starts; harmless.
