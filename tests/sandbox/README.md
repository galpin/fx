# Trying fx end to end

The script tests and evals check fx's parts. This checks the whole of it, by hand, against real GitHub, real agents and, where you have it, real herdr. Do it before calling a change to fx ready, and on each platform you care about.

## 1. Set up

With the fx plugin installed in your agent (from this checkout: `claude --plugin-dir ./plugin`), `gh` signed in and OpenSpec's CLI installed:

```bash
bash tests/sandbox/setup.sh
cd fx-sandbox
```

It creates a private repository, `fx-sandbox`, with a small Python app whose `page_count` misses a partly filled last page, sets up OpenSpec, creates fx's labels, and files four issues:

| Issue | What it is | What should happen |
| --- | --- | --- |
| page_count misses the last page | a clear bug | ready; a small fix |
| Show which page you are on | a clear feature | ready; needs a proposal |
| make paging better | too vague | needs info |
| Typo in the README | a typo | ready; no proposal |

Open your agent in `fx-sandbox`, inside a herdr tab if you're trying herdr. The numbers below are GitHub's; use the ones the script's issues got.

## 2. Check what fx needs

- [ ] `fx:check` shows every skill and tool as ok, and says how `fx:go` will start agents: in herdr tabs inside herdr, or by printed commands elsewhere.

## 3. Triage

- [ ] `fx:triage` on all four. The bug and the feature end up `ready`, each body in fx's format with the original kept, and a comment with `spec:` and `human:` lines. The typo gets `spec: no`.
- [ ] "make paging better" ends up `needs info`, with a few focused questions. Triage asks them with the agent's ask tool, posts your answers as one `**Answers**` comment and triages it again.
- [ ] `fx:new add a page_size default of 10` files a fifth issue and triages it.

## 4. A change with a proposal

- [ ] `fx:go` on the feature. In herdr, a tab `fx #<n>` opens with an agent; elsewhere, you get a command to run in a new terminal, for PowerShell on Windows.
- [ ] `fx:issues` shows it, with its agent working (herdr) or its worktree (elsewhere), and a `COST` such as `$0.42 310.5k` that grows as the agent works.
- [ ] The agent writes an OpenSpec proposal, opens a draft pull request, labels the issue `proposed` and `needs you`, and asks you to approve. `fx:issues` says it needs you.
- [ ] Ask for a change to the proposal; it revises. Approve it; it builds, runs the checks, tidies with `no-comments` and `unslop`, and starts `fx:review` itself.
- [ ] The review runs in herdr under the change agent, as `review #<n>`, or in its own tab when no change agent is running (or prints a command), posts its verdict on the pull request, and either sends findings back, which the agent fixes and asks for a new review, or comes back clean: the pull request is marked ready and the issue `ready to merge`.
- [ ] `fx:merge` writes a Conventional Commit, shows it, and on your word merges one commit with the proposal archived and `Fixes #<n>`. The issue closes, the tabs close, and the worktree and branch are gone. The issue has a comment with its cost in Proposal, Build and Review rows.
- [ ] `fx:costs` opens a page with a row for the merged issue, its cost by stage, and a totals row. Nothing in the repository changes.

## 5. The bug, with another agent reviewing

- [ ] `fx:go <bug> with codex` starts Codex instead (if you have it). Set `git config fx.reviewAgent claude`, and the review uses Claude Code. The review should accept a fix that rounds up, with a test for a partly filled page.

## 6. One agent proposes, another builds

- [ ] Define two agents with different models, such as `git config fx.agents.opus 'claude --model opus -n {name} {prompt}'` and `git config fx.agents.sonnet 'claude --model sonnet -n {name} {prompt}'`, and set `git config fx.proposeAgent opus` and `git config fx.buildAgent sonnet`.
- [ ] `fx:go` on an issue that triage marked `spec: yes` starts `opus`, which proposes and asks you to approve. Approve it: in herdr, its tab closes and `fx #<n>` opens again with `sonnet`, which builds without proposing again; elsewhere, you get a command that starts `sonnet`. `fx:review` and `fx:issues` find the new agent.
- [ ] `fx:go` on an issue that triage marked `spec: no` starts `sonnet`. Unset both settings afterwards.

## 7. Yolo

- [ ] `fx:go <typo> --yolo` labels it `yolo`, skips the proposal and goes straight to the fix, then to review. `fx:issues` shows its title as `yolo: …`.

## 7a. Poteto mode

- [ ] `fx:go <feature> --openspec` in a repository without an `openspec` folder refuses and says to run `openspec init`.
- [ ] `fx:go <an issue triage marked spec: yes> --poteto` starts the build agent, which follows pstack's `poteto-mode`, writes no proposal, asks for no approval, pushes, opens the draft pull request itself and starts `fx:review`.
- [ ] `git config fx.mode poteto`, then `fx:go` on another issue does the same, and `fx:check` lists `poteto-mode`. Unset it afterwards.

## 8. Throwing work away

- [ ] Start the fifth issue, then `fx:drop` it from your own agent: its pull request closes, the branch goes on GitHub and locally, the worktree is removed, the labels come off.
- [ ] Start it again and ask its own agent to drop it: it warns that its session will end, then everything is removed after it (on Windows, it says to finish with `fx:drop` from the main checkout).
- [ ] `fx:close` it: closed as not planned. `fx:close` on an issue that still has a change refuses.
- [ ] `fx:open <n>` opens an issue in the browser, or prints its address.

## 9. Clean up

```bash
cd .. && gh repo delete fx-sandbox
```

Note anything that surprised you as an issue on galpin/fx, with the platform, agent and whether it was in herdr.
