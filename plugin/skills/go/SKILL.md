---
name: go
description: "Start GitHub issues, each in its own git worktree with a coding agent that has the issue as its first prompt: in a new herdr tab inside herdr, or by a command to run elsewhere. Use when the person asks to start, work on or go with an issue."
argument-hint: "<issue> [issue...] [with <agent>] [yolo] [openspec|poteto]"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Start issues

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

Start each issue the person named:

```bash
bash fx.sh go <issue>
```

If they name an agent for it, such as "go 43 with codex", add `--agent <name>`: that agent does the whole change. If they say yolo, such as "go 43, yolo", add `--yolo`: the agent skips the proposal and the wait for their approval, and goes straight to building, and the issue is labelled `yolo`. The review and the merge still apply. Use it only when the person asks for it.

If they name a mode, such as "go 43 in poteto mode", add `--poteto` or `--openspec`. In OpenSpec mode the agent proposes, waits for their approval and builds, as above; it needs an `openspec` folder. In poteto mode it follows pstack's `poteto-mode` skill and builds without a proposal or approval. `git config fx.mode openspec` or `git config fx.mode poteto` sets the default, and a flag wins over it. With neither, the `openspec` folder decides. The issue keeps a flag's mode when it is started again.

It makes the issue's worktree and branch where fx keeps them, labels the issue `building`, and then starts the agent one of two ways:

- **Inside herdr,** when this session runs in a herdr terminal, it starts the agent as a herdr-core terminal in a new tab of this repository's herdr space, with the issue as its first prompt. On an issue whose agent is still running, it says so and does nothing.
- **Anywhere else,** it prints a command that starts the agent in the worktree, reading its first prompt from a file: a PowerShell command on Windows, a bash one elsewhere. Give the person that command exactly as printed, in a code block, and tell them to run it in a new terminal. Don't run it yourself.

`git config fx.launcher herdr` or `git config fx.launcher print` overrides the choice, and `git config fx.shell bash` or `git config fx.shell powershell` the command's shell. On an issue that already has a worktree, either way starts a new agent that carries on from its commits.

The agent follows `references/change.md` in this skill's folder: it writes an OpenSpec proposal and waits for the person's approval (unless triage said `spec: no`, the repository has no `openspec` folder, or it is in poteto mode), builds and tidies the change, opens a draft pull request, and asks for an independent review with `fx:review`.

Tell the person what it printed, in a line or two per issue. Don't work on the issues yourself, and don't send anything to the agents.

## No herdr space yet

Inside herdr, if it exits with status 3, no herdr space is set for this repository. Find the space's id, save it, and run `go` again:

1. `hc get` with no argument describes the terminal you are in. If its labels include `herdr.space=<id>`, that is the id.
2. Otherwise `herdr-app ls` lists the spaces with their folders. Take the one whose folder is this repository's root.
3. If neither gives it, ask the person.

```bash
git config fx.herdrSpace <id>
```

## Which agent

Without `--agent`, `go` starts the agent named by `git config fx.agent`, or Claude Code. It knows how to start `claude`, `codex` and `pi`. For any other agent, or to change how one starts, the person sets its command once, with `{prompt}` where the issue goes and, optionally, `{name}` for a session or tab name:

```bash
git config --global fx.agents.<agent> '<command> {prompt}'
```

In a repository with an `openspec` folder, `git config fx.proposeAgent <agent>` names the agent that proposes a change and `git config fx.buildAgent <agent>` the one that builds it. Each falls back to `fx.agent`. When they differ, the proposing agent hands over once the person approves: its session ends and the build agent starts in a fresh one, in the same worktree. A change with no proposal starts with the build agent.

Each placeholder stays one argument, whatever it holds. The command has no other quoting, so it can't contain arguments with spaces of its own. Only `claude` and `pi` name their session `fx #<issue>`; another agent's tab shows whatever title that agent sets.
