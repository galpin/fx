## 1. Reading cost

- [ ] 1.1 Add fixtures to `tests/`: a small session record for each of Claude Code (with a repeated message and a subagent file), Codex and pi, in a fake home, plus one for another worktree.
- [ ] 1.2 Add `plugin/prices.tsv` with current prices for the Claude and OpenAI models the agents offer, looked up from each provider's pricing page, not from memory.
- [ ] 1.3 Add `cost <worktree>` to `plugin/scripts/fx.sh`: a line per session and model from the three stores, priced from pi's figure or the table. Confirm each agent's variable for its home folder against its docs.
- [ ] 1.4 Tests: each agent's fixture gives the expected tokens and dollars; a repeated Claude Code message counts once; another worktree's sessions don't count; an unknown model has tokens and no dollars.

## 2. Showing it

- [ ] 2.1 Add the `COST` column to `issues`, for issues with a worktree, with tests for an issue in progress, one not started, and no `jq`.
- [ ] 2.2 In `merge`, post the cost comment after the merge and before `remove_change`; a failure prints one line and the merge completes. Tests for the comment's body, for no sessions, and for no `jq`.

## 3. Words

- [ ] 3.1 Say what the column and the comment are in `plugin/skills/issues/SKILL.md`, `plugin/skills/merge/SKILL.md` and `README.md`.
- [ ] 3.2 Add a CHANGELOG line under Added, and a step for cost to `tests/sandbox/README.md`.

## 4. Check

- [ ] 4.1 Run the tests, shellcheck and both `claude plugin validate` commands.
- [ ] 4.2 Run `cost` against this machine's real records for a past worktree of each agent, and compare Claude Code's dollars with what `/cost` showed for a session.
- [ ] 4.3 Try it end to end in the sandbox repository: the column while a change is in progress, and the comment after `fx:merge`.
