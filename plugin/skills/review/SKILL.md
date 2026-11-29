---
name: review
description: "Start an independent review of an issue's change: a fresh agent, which didn't write it, reviews it in herdr, under the change agent when it is running, and posts its verdict on the pull request. Use when the person or a change agent asks for a review."
argument-hint: "<issue> [with <agent>]"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *)
---

# Start a review

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

Start the review of the issue's change:

```bash
bash fx.sh review <issue>
```

If the person names an agent for the review, such as "review 43 with codex", add `--agent <name>`. A review by a different agent from the one that built the change is often a good idea. Without one, it uses `git config fx.reviewAgent`, then `fx.agent`, then Claude Code.

It needs the issue's worktree, with everything committed, and an open pull request for its branch. It starts a fresh agent there, following `references/reviewing.md` in this skill's folder: the checks, then whether the change does what was agreed, whether it's correct and no bigger than it needs to be, its comments and prose, the app itself, and how much human review it needs. That agent posts its verdict on the pull request and hands it back to fx. When a reviewer that has handed in its review is still open in herdr, fx sends that reviewer the new commit to review again instead.

As with `fx:go`, outside herdr it prints a command instead; give it to the person exactly as printed, in a code block, to run in a new terminal. If it exits with status 3, no herdr space is set: see "No herdr space yet" in fx's `go` skill.

Tell the person what it printed. Don't review the change yourself.
