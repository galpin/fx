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

```mermaid
%%{init: {"sequence": {"mirrorActors": false}}}%%
sequenceDiagram
    actor You
    participant Main as Your agent
    participant Change as Tab fx #35;43
    participant Review as Tab review #35;43
    participant GitHub

    You->>Main: fx:new "snooze from the notification"
    Main->>GitHub: files issue #35;43 and triages it
    You->>Main: fx:go 43
    Main->>Change: worktree and branch, an agent with the issue
    Change->>GitHub: OpenSpec proposal, in a draft pull request
    Change-->>You: the proposal is ready
    You->>Change: approve
    Note over Change: builds it, with the checks and the verify skill,<br/>then tidies it with no-comments and unslop
    loop until the review is clean
        Change->>Review: fx:review 43
        Note over Review: checks, OpenSpec, ponytail-review,<br/>comments, prose, the app,<br/>how much human review
        Review->>GitHub: its verdict, on the pull request
        Review-->>Change: any findings, to fix or waive
    end
    Review-->>You: ready to merge
    You->>Main: fx:merge 43
    Main->>GitHub: one commit, which closes the issue
    Main->>Change: stops the agents, removes the worktree
```

<sub>A change that needs no proposal, by triage's `spec: no`, goes straight to the build. `fx:issues` shows, at any time, what every agent is doing and what needs you. `fx:merge` refuses until the latest review is clean for the pull request's current commit.</sub>

## Install

### Claude Code

```
/plugin marketplace add galpin/factory
```

```
/plugin install fx@factory
```

This also installs the two plugins fx depends on, at the versions fx was tested with: [pstack](https://github.com/painhardcore/pstack) 1.2.1 and [ponytail](https://github.com/DietrichGebert/ponytail) 5.3.3. If you already have either from its own marketplace, you'll get it twice; uninstall one copy.

### Codex

```bash
codex plugin marketplace add galpin/factory
```

```bash
codex plugin add fx@factory
```

Codex doesn't install dependencies, so add pstack and ponytail yourself:

```bash
codex plugin marketplace add painhardcore/pstack
```

```bash
codex plugin add pstack@pstack
```

```bash
codex plugin marketplace add DietrichGebert/ponytail
```

```bash
codex plugin add ponytail@ponytail
```

ponytail's Codex plugin also asks you to trust its two hooks in `/hooks`.

### In each repository

fx needs the repository's `origin` on GitHub, and [OpenSpec](https://github.com/Fission-AI/OpenSpec) set up in it:

```bash
npm install -g @fission-ai/openspec
```

```bash
openspec init
```

Then, in your agent, run `fx:init` to create fx's labels on GitHub, and `fx:check` to see that nothing is missing.

Last, ask your agent to run `create-verification-skill` (`/pstack:create-verification-skill` in Claude Code). It writes a `verify-<app>` skill that lets agents drive your app to prove a change works. It writes it into the folder of the agent you run it in, `.claude/skills/` or `.agents/skills/`; if you use both agents, copy it to the other folder too. `fx:check` says when it's missing from one.

### Tools

fx runs `git`, [`gh`](https://cli.github.com/) (signed in) and `openspec`. In herdr it also runs herdr-core's `hc` to start and watch agents, and reads agents' states with `jq`; without `jq`, `fx:issues` falls back to showing each change instead. On Windows, fx runs in Git Bash or WSL.

## What fx uses from other plugins

| Skill | From | What fx uses it for |
| --- | --- | --- |
| `create-verification-skill` | pstack | writes the project's verify skill, once per project |
| `no-comments` | pstack | the change agent removes needless comments before review |
| `unslop` | pstack | the change agent cuts AI tells from the prose it wrote before review |
| `ponytail-review` | ponytail | the review: is the change correct, safe, tested, and no bigger than it needs to be |
| `openspec-propose`, `openspec-apply-change`, `openspec-verify-change` | OpenSpec | proposals before building, and checking the build against its proposal |

## Working on fx

Load the plugin from this checkout instead of an installed copy:

```bash
claude --plugin-dir ./plugin
```

```bash
claude plugin validate ./plugin
```
