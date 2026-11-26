---
name: fx
description: Work through this repository's GitHub issues the fx way - triage an issue, start one in its own worktree with a coding agent in a new herdr tab, list open issues with what needs the person, or drop an issue's change. Use when the person asks to triage, start, work on, list or drop issues, or names one of fx's actions (triage, go, issues, drop).
argument-hint: <triage|go|issues|drop> [issue...]
allowed-tools: Bash(bash .agents/skills/fx/scripts/fx.sh:*), Bash(gh issue view:*), Bash(gh issue edit:*), Bash(gh issue comment:*), Bash(hc read:*)
---

# fx

The person names an action and, for most, one or more issue numbers, such as `go 43 47` or `issues`. If they name no action, work out which one they mean from what they ask; if you can't tell, ask.

The steps that are the same every time are in `scripts/fx.sh` in this skill's folder. Run it from the repository root, as `bash .agents/skills/fx/scripts/fx.sh <action> ...`; if the skill is installed in your home directory instead, use the script's path there. Its errors say what to do next: show them to the person.

## triage

Read `references/triage.md` in this skill's folder and follow it for each issue.

## go

Start each issue:

```bash
bash .agents/skills/fx/scripts/fx.sh go <issue>
```

If the person names an agent for it, such as "go 43 with codex", add `--agent <name>`.

It makes the issue's worktree and branch where fx keeps them, starts the agent there as a herdr-core terminal in a new tab of this repository's herdr space, with the issue as its first prompt, and labels the issue `fx: building`. On an issue that already has a worktree, it starts a new agent that carries on from its commits; on one whose agent is still running, it says so and does nothing.

Tell the person what it printed, in a line or two per issue. Don't work on the issues yourself, and don't send anything to the agents.

If it exits with status 3, no herdr space is set for this repository. Find the space's id, save it, and run `go` again:

1. `hc get` with no argument describes the terminal you are in. If its labels include `herdr.space=<id>`, that is the id.
2. Otherwise `herdr-app ls` lists the spaces with their folders. Take the one whose folder is this repository's root.
3. If neither gives it, ask the person.

```bash
git config fx.herdrSpace <id>
```

### Which agent

Without `--agent`, `go` starts the agent named by `git config fx.agent`, or Claude Code. It knows how to start `claude`, `codex` and `opencode`. For any other agent, or to change how one starts, the person sets its command once, with `{prompt}` where the issue goes and, optionally, `{name}` for a session or tab name:

```bash
git config --global fx.agents.<agent> '<command> {prompt}'
```

Each placeholder stays one argument, whatever it holds. The command has no other quoting, so it can't contain arguments with spaces of its own. Only `claude` names its tab `fx #<issue>`; another agent's tab shows whatever title that agent sets.

## issues

```bash
bash .agents/skills/fx/scripts/fx.sh issues
```

It prints every open issue, newest first, with its kind and `fx:` stage, the state of its agent in herdr (blocked, working, done, idle, exited, or running when herdr reports no status), and the next step.

Show the person the table as it is, in a code block. Under it, list what needs them, most urgent first:

1. **Blocked agents.** Read the end of each one's screen with `hc read <terminal> --lines 40` and say in one line what it is waiting for. The line under the table names the terminals, such as `factory-47` for #47.
2. **Agents that are done or idle,** with what each says it did, read the same way.
3. **Everything else whose next step starts with `needs you`.**

Leave out what needs nothing from them. Don't start, stop or message any agent.

## drop

When the person names no issue, drop the one whose worktree you are in, if you are in one: its branch is `fx/<issue>-…`. Otherwise ask which.

Dropping throws work away, so look first. Find the issue's worktree in `git worktree list`, the one on the branch `fx/<issue>-…`, and check for uncommitted changes and for commits that were never pushed:

```bash
git -C <worktree> status --short
```

```bash
git -C <worktree> log --oneline HEAD --not --remotes
```

If there are either, show them and ask before going on, unless the person already said to throw that work away. Then run it with the issue's number, or with none from inside its worktree:

```bash
bash .agents/skills/fx/scripts/fx.sh drop [issue]
```

It closes the issue's open pull request, deletes its branch on origin, takes the `fx:` labels off the issue, then stops the issue's agent and removes its worktree and local branch. The issue stays open; closing it is the person's call. Tell them what it printed.

If you are the issue's own agent, stopping you is the last step: say so before you run it, because the session ends and the rest finishes after you.

## Setting up

`fx-skills init` puts this skill in a repository, links it for Claude Code and creates the labels it uses:

```bash
uvx --from "git+https://github.com/galpin/factory#subdirectory=python" fx-skills init
```
