## 1. Reading cost

- [ ] 1.1 Add fixtures to `tests/`: a small session record for each of Claude Code (with a repeated message and a subagent file), Codex and pi, in a fake home, with timestamps either side of an approval and a reviewer's session, plus one for another worktree.
- [ ] 1.2 Add `prices` to `plugin/scripts/fx.sh`: the path of fx's copy of LiteLLM's price list, downloaded with `gh api` when missing or more than a day old, the old copy kept when a download fails. Have `tests/fakes/gh` serve a small list.
- [ ] 1.2a End `prompt` and `review_prompt` with the role marker, with a test for each.
- [ ] 1.3 Add `cost <worktree> [approved at]` to `plugin/scripts/fx.sh`: a line per stage, agent and model from the three stores, Review by the marker in the first prompt and Proposal or Build by each record's timestamp, priced from pi's figure or the list. Confirm each agent's variable for its home folder against its docs, and that pi's messages carry a timestamp.
- [ ] 1.4 Tests: each agent's fixture gives the expected tokens and dollars; a repeated Claude Code message counts once; another worktree's sessions don't count; an unknown model has tokens and no dollars; usage splits into Proposal and Build at the approval, is all Build without one, and a reviewer's is Review; a fresh copy isn't downloaded again; a failed download uses the old copy, and with none gives tokens only.

## 2. Showing it

- [ ] 2.1 Add the `COST` column to `issues`, for issues with a worktree, with tests for an issue in progress, one not started, and no `jq`.
- [ ] 2.2 In `merge`, read the approval's time from the issue's label events, have `tests/fakes/gh` serve them, and post the cost comment after the merge and before `remove_change`; a failure prints one line and the merge completes. Tests for the comment's body, for no sessions, and for no `jq`.

## 3. Words

- [ ] 3.1 Say what the column and the comment are in `plugin/skills/issues/SKILL.md`, `plugin/skills/merge/SKILL.md` and `README.md`.
- [ ] 3.2 Add a CHANGELOG line under Added, and a step for cost to `tests/sandbox/README.md`.

## 4. Check

- [ ] 4.1 Run the tests, shellcheck and both `claude plugin validate` commands.
- [ ] 4.2 Run `cost` against this machine's real records for a past worktree of each agent, and compare Claude Code's dollars with what `/cost` showed for a session, and the list's prices for the models used with the providers' pricing pages.
- [ ] 4.3 Try it end to end in the sandbox repository: the column while a change is in progress, and the comment after `fx:merge`.
