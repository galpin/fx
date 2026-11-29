# fx

fx works through a repository's GitHub issues with coding agents. You file and triage issues, then start each one in its own git worktree with an agent working on it. You see where every change stands and what needs you, and drop work you don't want. It runs in Claude Code and Codex, as a plugin for each.

fx works best inside [herdr](https://herdr.dev): `fx:go` opens each agent in its own herdr tab, and `fx:issues` shows whether each agent is working or waiting on you. Elsewhere, `fx:go` prints the command to start each agent in a terminal of your own (for PowerShell on Windows, for bash elsewhere; `git config fx.shell` changes it), and `fx:issues` shows each change's worktree, commits and pull request instead. fx tells which by whether it is running in a herdr terminal; `git config fx.launcher <herdr|print>` overrides it.

| | Claude Code | Codex |
| --- | --- | --- |
| create fx's labels in a repository | `/fx:init` | `$fx:init` |
| check what fx needs | `/fx:check` | `$fx:check` |
| file an idea as an issue, then triage it | `/fx:new <idea>` | `$fx:new <idea>` |
| triage an issue | `/fx:triage 43` | `$fx:triage 43` |
| start an issue in its own worktree and agent | `/fx:go 43` | `$fx:go 43` |
| list open issues and what needs you | `/fx:issues` | `$fx:issues` |
| open an issue on GitHub | `/fx:open 43` | `$fx:open 43` |
| review an issue's change, by an agent that didn't write it | `/fx:review 43` | `$fx:review 43` |
| merge it as one commit | `/fx:merge 43` | `$fx:merge 43` |
| throw an issue's change away | `/fx:drop 43` | `$fx:drop 43` |
| close an issue as not planned | `/fx:close 43` | `$fx:close 43` |

`open`, `merge` and `drop` take the current worktree's issue when given no number. The change agent starts `fx:review` itself when it's done. Asking in words, such as "start issue 43", works too.

## How a feature goes, in herdr

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/workflow-dark.svg">
  <img alt="Issue 43 going through fx: you file and start it; its own agent proposes, you approve, it builds; a fresh agent reviews it, sending findings back until it's clean; you merge it." src="docs/workflow-light.svg">
</picture>

1. **You** ask your agent for `fx:new snooze reminders from the notification`. It files the idea as issue #43 and triages it: rewrites it into fx's format, and decides whether it needs a proposal and how much human review.
2. **You** ask for `fx:go 43`. fx makes the issue's worktree and branch, and opens a tab, **fx #43**, with an agent that has the issue as its first message.
3. **fx #43** writes an OpenSpec proposal, puts it in a draft pull request, and asks you to approve it. **You** approve it, or say what to change, in that tab. A small change that triage says needs no proposal skips this step, and so does one you start with `fx:go 43 --yolo`, which is labelled `fx: yolo`. In a repository without OpenSpec, every change skips it.
4. **fx #43** builds it, running the project's checks and, when the app's behaviour changes, its verify skill. It tidies its own work with `no-comments` and `unslop`, then asks for a review with `fx:review 43`.
5. **review #43** starts under **fx #43** in herdr, with an agent that didn't write the change. It runs the checks, compares the change with its proposal, reviews it with `ponytail-review`, reads its comments and prose, tries it in the app, and decides how much human review it needs. It posts its verdict on the pull request. Findings go back to **fx #43**, which fixes or waives each one and asks for another review. In herdr the same reviewer takes it, checking that its findings were fixed and reading what changed since.
6. Once a review is clean, **you** ask for `fx:merge 43`, or for `fx:merge` in the issue's own session. It lands as one Conventional Commit, with the proposal archived, and the agents, the worktree and the branch go.

At any point, `fx:issues` shows every open issue, what each agent is doing, and what needs you.

## Install

### Claude Code

fx uses skills from two other plugins, [pstack](https://github.com/painhardcore/pstack) and [ponytail](https://github.com/DietrichGebert/ponytail), so install them too, each from its own marketplace:

```
/plugin marketplace add galpin/factory
/plugin install fx@factory
/plugin marketplace add painhardcore/pstack
/plugin install pstack@pstack
/plugin marketplace add DietrichGebert/ponytail
/plugin install ponytail@ponytail
```

`fx:check` says if either is missing. ponytail mentions settings for its status band and a webhook; they're optional, and fx needs none of them.

### Codex

As in Claude Code, this installs pstack and ponytail too:

```bash
codex plugin marketplace add galpin/factory
codex plugin add fx@factory
codex plugin marketplace add painhardcore/pstack
codex plugin add pstack@pstack
codex plugin marketplace add DietrichGebert/ponytail
codex plugin add ponytail@ponytail
```

ponytail's Codex plugin also asks you to trust its two hooks in `/hooks`.

### pi

[pi](https://pi.dev) loads fx's skills from this repository's `package.json`. As in Claude Code, this installs pstack and ponytail too:

```bash
pi install git:github.com/galpin/factory
pi install git:github.com/painhardcore/pstack
pi install git:github.com/DietrichGebert/ponytail
```

In each repository that uses OpenSpec, choose pi when `openspec init` asks for your tools, or run `openspec init --tools pi`, so pi gets OpenSpec's skills.

`pi update --extensions` picks up new commits. pi has no tool for asking you questions, so the skills ask in chat unless you install one, such as [rpiv-ask-user-question](https://github.com/juicesharp/rpiv-mono): `pi install npm:@juicesharp/rpiv-ask-user-question`. In herdr, add [pi-herdr-ask-user-bridge](https://github.com/wermarter/pi-herdr-ask-user-bridge) so an agent waiting on a question shows as blocked. `fx:check` says if either is missing.

### In each repository

fx needs the repository's `origin` on GitHub.

[OpenSpec](https://github.com/Fission-AI/OpenSpec) is optional, and the repository's `openspec` folder decides whether fx uses it. With the folder, the change agent writes an OpenSpec proposal for you to approve before it builds, unless triage says the change needs none, and `fx:merge` archives it. Without it, the change agent builds straight from the issue, and triage and review write `spec: n/a`. To use OpenSpec, set it up in the repository, which creates the folder:

```bash
npm install -g @fission-ai/openspec
openspec init
```

Then, in your agent, run `fx:init` to create fx's labels on GitHub, and `fx:check` to see that nothing is missing.

Last, ask your agent to run `create-verification-skill` (`/pstack:create-verification-skill` in Claude Code). It writes a `verify-<app>` skill that lets agents drive your app to prove a change works. It writes it into the folder of the agent you run it in, `.claude/skills/` or `.agents/skills/`; if you use both agents, copy it to the other folder too. `fx:check` says when it's missing from one.

### Tools

fx runs `git`, [`gh`](https://cli.github.com/) (signed in) and, in a repository with an `openspec` folder, `openspec`. In herdr it also runs herdr-core's `hc` to start and watch agents, and reads agents' states with `jq`; without `jq`, `fx:issues` falls back to showing each change instead. On Windows, fx runs in Git Bash or WSL.

## What fx uses from other plugins

| Skill | From | What fx uses it for |
| --- | --- | --- |
| `create-verification-skill` | pstack | writes the project's verify skill, once per project |
| `no-comments` | pstack | the change agent removes needless comments before review |
| `unslop` | pstack | the change agent cuts AI tells from the prose it wrote before review |
| `ponytail-review` | ponytail | the review: is the change correct, safe, tested, and no bigger than it needs to be |
| `openspec-propose`, `openspec-apply-change`, `openspec-verify-change` | OpenSpec | proposals before building, and checking the build against its proposal; needed only in a repository with an `openspec` folder |

## Working on fx

Load the plugin from this checkout instead of an installed copy, and validate it:

```bash
claude --plugin-dir ./plugin
claude plugin validate ./plugin
```
