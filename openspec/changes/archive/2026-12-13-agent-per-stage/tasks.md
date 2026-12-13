## 1. Choosing the agent

- [x] 1.1 In `go` in `plugin/scripts/fx.sh`, work out whether the change is at the propose stage (the four conditions in design.md), reading the latest fx comment's `spec:` line from the `gh issue view` call it already makes. Have `tests/fakes/gh` serve comments to it if it doesn't. Verify with tests: propose stage for `spec: yes` and for no triage comment; build stage for `spec: no`, `spec: n/a`, `--yolo`, a `yolo` label and no `openspec` folder.
- [x] 1.2 Pick the agent by stage: `--agent`, else `fx.proposeAgent` or `fx.buildAgent`, else `fx.agent`, else `claude`. Verify with tests: each setting starts its agent at its stage, each falls back to `fx.agent`, `--agent` beats both, and an agent with no command is refused with the `git config fx.agents.<agent>` hint.

## 2. Handing over

- [x] 2.1 When `go` starts a propose agent whose build agent differs, add the handover line to `prompt`: on approval run `bash fx.sh build <issue>` in place of `stage <issue> building`, then stop. Verify with tests: the line is there when the agents differ, and absent when they are the same or `--agent` is given.
- [x] 2.2 When `go` starts an agent on an approved proposal (the branch adds a `proposal.md` and the issue isn't labelled `proposed`), have `prompt` say it is approved and to build, and include each such `proposal.md` with its path. Verify with tests: the build agent and the proposal's text for a `building` issue with a committed proposal; the propose agent and no such text while it is labelled `proposed`.
- [x] 2.3 Add `build <issue>` to `fx.sh` and its usage line: label `building`; in herdr with a live change agent, detached, kill it, wait for `hc rm`, and run `go <issue>` with `HC_TERMINAL_ID` set to the old terminal's `fx.from`, logging to `fx-build.log` in the worktree's git folder; otherwise run `go <issue>` directly. Verify with tests: in herdr the old terminal is gone, the one change terminal runs the build agent with the proposal in its argv and keeps the first `fx.from`; outside herdr the output is the command to run; the label is `building` in both.
- [x] 2.4 Verify with a test that `reviewed … findings` after a handover reaches the build agent's terminal.

## 3. Words

- [x] 3.1 In `plugin/skills/go/references/change.md` step 2, say that when the first message has a handover line, the agent tells the person the build agent is taking over, runs `fx.sh build <issue>` instead of `stage <issue> building`, passes on a printed command if there is one, and stops. In step 1, say that a first message with an approved proposal means go to 3. Verify by reading both paths against the prompts from 2.1 and 2.2.
- [x] 3.2 Add `fx.proposeAgent` and `fx.buildAgent` to `README.md`'s settings table with an `fx.agents.<agent>` example that names a model, note in the `fx:go` row and in `plugin/skills/go/SKILL.md` that `--agent` names one agent for the whole change, and add a CHANGELOG line under Added. Verify the README and the script agree.
- [x] 3.3 Add a handover step to `tests/sandbox/README.md`. Verify it reads as a step a person can follow.

## 4. Check

- [x] 4.1 Run `bash tests/fx.test.sh`, the `shellcheck` command from `AGENTS.md`, and both `claude plugin validate` commands; all pass.
- [x] 4.2 Run `bash tests/evals.sh --tag change`, since `change.md` changed; it passes.
- [x] 4.3 Try it end to end in the sandbox repository, in herdr: two agents defined with `fx.agents.<agent>` commands that name different models, an issue proposed by one, approved, and built by the other; then `fx:review` reaches the build agent. Done on 2026-12-13 in `galpin/fx-sandbox-314`: `opus` proposed, its terminal ended on approval, `sonnet` started under the same name with the first `fx.from`, built, and took the review's findings. Not tried there: the `spec: no` start and the printed command outside herdr, which the tests cover.
