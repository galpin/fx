# fx

fx turns your repository's GitHub issues into merged pull requests, each built by its own coding agent in its own git worktree. You file and triage the issues, approve the plans and merge the results. The agents write, test and review the code.

fx is a plugin for [Claude Code](https://claude.com/claude-code), [Codex](https://github.com/openai/codex) and [pi](https://pi.dev). It's experimental, and it changes between releases. See [CHANGELOG.md](CHANGELOG.md).

## What you get

- **Triage.** `fx:new` files an idea in your words, then rewrites it into a clear issue, asks you what's missing, and decides whether it needs a proposal and how much human review.
- **One agent per issue.** `fx:go 43` gives issue #43 its own worktree, branch and agent, so agents can build several issues at once without touching each other's files.
- **Plans before code.** In a repository that uses [OpenSpec](https://github.com/Fission-AI/OpenSpec), the agent writes a proposal and waits for your approval before building.
- **Independent review.** A second agent, which didn't write the change, reviews it. The change agent fixes the findings and asks again until a review is clean.
- **What each issue cost.** `fx:issues` shows what each issue's agents have spent so far, and `fx:merge` records it on the issue by stage: proposal, build and review. `fx:costs` puts what every merged change cost on one page, and in `costs.json` for other programs.
- **One commit per issue.** `fx:merge 43` squashes the change into one Conventional Commit and cleans up the worktree, branch and agents.
- **A list of what needs you.** `fx:issues` lists every open issue, what its agent is doing, and what's waiting on you.

fx works best inside [herdr](https://herdr.dev), where each agent gets its own tab and fx can tell when one is waiting on you. It works without herdr too: `fx:go` prints the command to start each agent in a terminal of your own.

## Quick start

In Claude Code, install fx and the two plugins whose skills it uses, [pstack](https://github.com/painhardcore/pstack) and [ponytail](https://github.com/DietrichGebert/ponytail):

```
/plugin marketplace add galpin/fx
/plugin marketplace add painhardcore/pstack
/plugin marketplace add DietrichGebert/ponytail
/plugin install fx@fx
/plugin install pstack@pstack
/plugin install ponytail@ponytail
```

Then, in a repository whose `origin` is on GitHub, with [`gh`](https://cli.github.com/) signed in:

```
/fx:init                                    # create fx's labels on GitHub
/fx:check                                   # see that nothing is missing
/fx:new snooze reminders from the notification
/fx:go 43                                   # start the issue fx:new filed
```

For Codex and pi, see [Install](#install).

## How a change goes

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/workflow-dark.svg">
  <img alt="Issue 43 going through fx: you file and start it; its agent proposes and you approve the plan; it builds; a second agent reviews it, sending findings back until a review is clean; you merge it." src="docs/workflow-light.svg">
</picture>

1. **File it.** `fx:new <idea>` files the issue and triages it, asking you anything that's unclear.
2. **Start it.** `fx:go 43` gives the issue its own worktree and agent.
3. **Approve the plan.** The agent proposes the change and waits for your approval, unless the change is small enough to need no proposal.
4. **Let it build.** The agent builds and tests the change, opens a pull request, and asks for a review.
5. **Let it be reviewed.** A second agent reviews the change, and the first fixes what it finds, until a review is clean. To iterate with the agent first, tell it to hold the review, and to review it when you are done.
6. **Merge it.** `fx:merge 43` merges it as one commit and cleans up.

Everything happens on GitHub: triage's verdict and questions are comments on the issue, the proposal and the change are a pull request, each review is a comment on it, and the merge closes the issue.

## Commands

Each command is a skill. In Claude Code, run it as `/fx:<command>`, and in Codex as `$fx:<command>`. In any agent, you can also ask in words, such as "start issue 43".

| Command | What it does |
| --- | --- |
| `fx:issues` | Lists the open issues, each agent's state, what each has cost, and what needs you. |
| `fx:costs` | Opens a page with what each merged change cost by stage, and what they cost together. |
| `fx:init` | Creates fx's labels in the repository on GitHub. |
| `fx:check` | Checks that your agents have the skills fx needs and the tools it runs are installed. |
| `fx:herdr` | Installs or upgrades fx's herdr layout: Mission Control, what merged changes cost, the agents and the selected one. It lists the open issues by stage with their next steps, with Triage and Go buttons that ask Mission Control's agent; while agents build, the list sits above them and scrolls. The title bar shows the first tab and the tabs you make by their herdr names. The panel button in the title bar turns fx off for one space, so it works as an ordinary herdr space. It copies the layout and its `fx-stack` mod into herdr's folder and adds the layout's keys to your `keys.json`; it asks before replacing a layout you changed. Needs `jq`. |
| `fx:new <idea>` | Files an idea as an issue in your words, then triages it. |
| `fx:triage 43` | Rewrites an issue into fx's format, asks what's missing, and decides how much review it needs. |
| `fx:go 43` | Starts an issue in its own worktree with its own agent. Add `--agent codex` for another agent to do the whole change, `--yolo` to skip the proposal, or `--openspec` or `--poteto` to choose the mode: an OpenSpec proposal and your approval, or pstack's poteto-mode, which builds without either. |
| `fx:open 43` | Opens an issue on GitHub. |
| `fx:review 43` | Reviews an issue's change with an agent that didn't write it. The change agent runs this itself. |
| `fx:merge 43` | Merges a change as one commit after a clean review, records what it cost on the issue, and cleans up. |
| `fx:drop 43` | Throws an issue's change away: its agent, worktree, branch and draft pull request. |
| `fx:close 43` | Closes an issue as not planned. |

`open`, `merge` and `drop` take the current worktree's issue when you give no number.

### Labels

fx tracks each issue's stage with a label, which `fx:init` creates. Triage sets the first: `needs info`, `parent` or `ready`. fx sets the rest, from `fx:go` to `fx:merge`.

| Label | Meaning |
| --- | --- |
| `needs info` | Triage has questions for you. |
| `parent` | Too big for one change. Break it into sub-issues first. |
| `ready` | Ready to start with `fx:go`. |
| `proposed` | Its agent has proposed the change and waits for your approval. |
| `building` | An agent is working on it. |
| `ready to merge` | Its latest review is clean. |
| `merged` | Merged. |
| `needs you` | Waiting on you, alongside its stage. |
| `yolo` | Started with `--yolo`, without a proposal. |

Triage also labels each issue with its kind: `bug`, `enhancement`, `performance`, `documentation`, `chore` or `question`. An issue it judges not planned gets `duplicate` or `wontfix` instead of a stage, for you to close with `fx:close`.

## Install

fx needs the skills from pstack and ponytail in every agent you use it with. `fx:check` says if any are missing.

### Claude Code

```
/plugin marketplace add galpin/fx
/plugin install fx@fx
/plugin marketplace add painhardcore/pstack
/plugin install pstack@pstack
/plugin marketplace add DietrichGebert/ponytail
/plugin install ponytail@ponytail
```

ponytail mentions settings for its status band and a webhook. They're optional, and fx needs none of them.

### Codex

```bash
codex plugin marketplace add galpin/fx
codex plugin add fx@fx
codex plugin marketplace add painhardcore/pstack
codex plugin add pstack@pstack
codex plugin marketplace add DietrichGebert/ponytail
codex plugin add ponytail@ponytail
```

ponytail's Codex plugin also asks you to trust its two hooks in `/hooks`.

### pi

```bash
pi install git:github.com/galpin/fx
pi install git:github.com/painhardcore/pstack
pi install git:github.com/DietrichGebert/ponytail
```

`pi update --extensions` picks up new commits. pi has no tool for asking you questions, so fx's skills ask in chat unless you install one, such as [rpiv-ask-user-question](https://github.com/juicesharp/rpiv-mono): `pi install npm:@juicesharp/rpiv-ask-user-question`. In herdr, add [pi-herdr-ask-user-bridge](https://github.com/wermarter/pi-herdr-ask-user-bridge) so an agent waiting on a question shows as blocked.

### Tools

fx runs `git` and [`gh`](https://cli.github.com/), signed in. In herdr it also runs herdr-core's `hc` to start and watch agents, and `jq` to read their states; without `jq`, `fx:issues` shows each change's worktree and pull request instead. Costs need `jq` everywhere. On Windows, fx runs in Git Bash or WSL.

## Set up a repository

fx needs the repository's `origin` on GitHub. In your agent, run `fx:init` to create fx's labels, then `fx:check`.

**OpenSpec is optional.** If the repository has an `openspec` folder at its root, the change agent writes a proposal for you to approve before it builds, and `fx:merge` archives it. Without the folder, the agent builds straight from the issue. To use it:

```bash
npm install -g @fission-ai/openspec
openspec init      # with pi, choose pi when asked, or run: openspec init --tools pi
```

**Add a verify skill.** Ask your agent to run pstack's `create-verification-skill` (`/pstack:create-verification-skill` in Claude Code). It writes a `verify-<app>` skill that lets agents drive your app to prove a change works. It goes in the folder of the agent you run it in, `.claude/skills/` or `.agents/skills/`. If you use Claude Code and Codex, copy it to the other folder. `fx:check` says which folder is missing it.

### What fx uses from other plugins

| Skill | From | What fx uses it for |
| --- | --- | --- |
| `create-verification-skill` | pstack | Writes the project's verify skill, once per project. |
| `no-comments` | pstack | The change agent removes needless comments before review. |
| `unslop` | pstack | The change agent cuts AI tells from the prose it wrote before review. |
| `ponytail-review` | ponytail | Reviews whether the change is correct, safe, tested, and no bigger than it needs to be. |
| `openspec-propose`, `openspec-apply-change`, `openspec-verify-change` | OpenSpec | Proposals before building, and checking the build against its proposal. Only in a repository with an `openspec` folder. |

## Settings

fx reads these with `git config`, per repository or with `--global`:

| Setting | What it does |
| --- | --- |
| `fx.agent` | The agent `fx:go` starts: `claude` (the default), `codex`, `pi`, or one you define. |
| `fx.reviewAgent` | The agent `fx:review` starts, if it should differ from `fx.agent`. |
| `fx.proposeAgent` | With OpenSpec, the agent that writes a change's proposal, if it should differ from `fx.agent`. |
| `fx.buildAgent` | The agent that builds a change, if it should differ from `fx.agent`. When it differs from the propose agent, it starts in a fresh session once you approve the proposal, and the proposing agent's session ends. It also does the changes that have no proposal. |
| `fx.agents.<agent>` | How to start an agent, such as `'myagent --task {prompt}'`. `{prompt}` is the issue, and `{name}` is an optional tab name. To choose a model, define an agent whose command names it, such as `'claude --model opus -n {name} {prompt}'`. |
| `fx.mode` | `openspec` or `poteto`: how `fx:go` plans a change when you pass neither `--openspec` nor `--poteto`. Unset, it uses OpenSpec when the repository has an `openspec` folder. |
| `fx.launcher` | `herdr` or `print`, to override whether fx opens herdr tabs or prints commands. |
| `fx.shell` | `bash` or `powershell`, for the commands fx prints. |
| `fx.herdrSpace` | The herdr space fx opens tabs in. `fx:go` finds and saves it the first time. |

## Working on fx

[AGENTS.md](AGENTS.md) describes the layout, the tests and how changes are made. To try the plugin from a checkout instead of an installed copy:

```bash
claude --plugin-dir ./plugin
claude plugin validate ./plugin
bash tests/fx.test.sh
```
