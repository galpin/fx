---
name: fx
description: Work through this repository's GitHub issues the fx way - file an idea as a new issue, triage an issue, start one in its own worktree with a coding agent in a new herdr tab, list open issues with what needs the person, open one on GitHub, or drop an issue's change. Use when the person asks to file, triage, start, work on, list, open or drop issues, or names one of fx's actions (new-issue, triage, go, issues, open-issue, drop, check).
argument-hint: <new-issue|triage|go|issues|open-issue|drop|check> [issue...]
allowed-tools: Bash(bash .agents/skills/fx/scripts/fx.sh:*), Bash(gh issue view:*), Bash(gh issue create:*), Bash(gh issue edit:*), Bash(gh issue comment:*), Bash(hc read:*)
---

# fx

The person names an action and, for most, one or more issue numbers, such as `go 43 47` or `issues`. If they name no action, work out which one they mean from what they ask; if you can't tell, ask.

The steps that are the same every time are in `scripts/fx.sh` in this skill's folder. Run it as `bash .agents/skills/fx/scripts/fx.sh <action> ...` from the repository root, or from an issue's worktree, which has the same path; if the skill is installed in your home directory instead, use the script's path there. Its errors say what to do next: show them to the person.

## new-issue

File what the person describes as a GitHub issue, then triage it. Several separate ideas make one issue each.

Write it in their words, inventing nothing: a title that says plainly what the issue is about, and a body that says what they want and why, what it is done when, and what is out of scope, as far as they said. Leave gaps as gaps; triage asks for what is missing. Write the body to a temporary file, then:

```bash
gh issue create --title "<title>" --body-file <file>
```

It prints the issue's address, which ends in its number. Then triage it, as below, and tell the person the number and the verdict. If it is ready, say they can start it with `go`.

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

## open-issue

Open an issue on GitHub in the person's browser, by its number, or with none from inside an issue's worktree:

```bash
bash .agents/skills/fx/scripts/fx.sh open-issue [issue]
```

When no browser can be opened, as in some remote shells, it prints the issue's address instead; give that to the person.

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

## check

See whether each installed agent has the skills and tools fx needs:

```bash
bash .agents/skills/fx/scripts/fx.sh check
```

Show the person its output as it is. For anything missing, give them the install line from the README of `fx-skills` in galpin/factory. A skill marked `plugin` is there, under the plugin's name, such as `/pstack:unslop`.

## Setting up

`fx-skills init` puts this skill in a repository, links it for Claude Code and creates the labels it uses:

```bash
uvx --from "git+https://github.com/galpin/factory#subdirectory=python" fx-skills init
```
