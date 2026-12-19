---
name: merge
description: "Merge an issue's change as one Conventional Commit, once its latest fx review is clean, and clean up its agents, worktree and branches. Use when the person asks to merge an issue's change."
argument-hint: "[issue]"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *), Bash(gh pr view *), Bash(gh pr diff *)
---

# Merge a change

fx's fixed steps are in its script, written `fx.sh` below: `scripts/fx.sh` in this plugin's folder, two folders above this skill's folder. Run it with bash, by its full path: `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh"` in Claude Code, which fills in that folder. If `${CLAUDE_PLUGIN_ROOT}` appears here as written, your agent doesn't fill it in: work the path out from this skill's folder instead. The script's errors say what to do next; show them to the person. Answer the person in Markdown, with a Markdown table for anything that is a table.

Merge only when the person says so. When they name no issue, merge the one whose worktree you are in.

## 1. Write the commit message

Read the issue, the pull request and its diff (`gh pr view <pull request>`, `gh pr diff <pull request>`), and write one [Conventional Commit](https://www.conventionalcommits.org/):

- **Type,** from the issue's kind: a bug is `fix`, an enhancement `feat`, performance `perf`, documentation `docs`, a chore `chore`. A change that only restructures code is `refactor`. One that breaks a public contract adds `!` and a `BREAKING CHANGE:` footer.
- **Scope:** the capability the change's spec deltas touch, when there's one.
- **Subject:** what the change does, in the imperative, in under 72 characters.
- **Body:** why, in a few plain lines. fx adds `Fixes #<issue>` itself.

## 2. Merge

Write the body to a temporary file, then:

```bash
bash fx.sh merge <issue> "<subject>" <file>
```

It refuses unless the latest fx review of the pull request is clean and was of its current commit, or of the commit before fx's own `chore(spec): archive …` commits, and no check on the pull request has failed or is still running. If it refuses, tell the person why, as it says. When GitHub refuses the merge just after fx pushed the archive, run the same `fx.sh merge` again: the review still counts. Otherwise it:

1. archives the change's OpenSpec proposal into the branch, so the whole change stays one commit;
2. squash-merges the pull request with your message, labels the issue `merged`, comments on the issue with what it cost by stage, agent and model, and, inside herdr, tells the session that ran `fx:go` for it, unless that is this session;
3. fast-forwards the main checkout's copy of the base branch to `origin`, or says to run `git pull` when it can't;
4. stops the issue's agents, and removes its worktree and branches, as `fx:drop` does.

Add `--skip-checks` at the end only when the person asks to merge anyway, such as when the checks can't run at all. It merges without a clean review of the current commit and with checks that failed or are still running, and still does all four steps above. Before you use it, tell the person what it skips: which checks failed or are running (`gh pr checks <pull request>`) and whether the latest review is missing, found things or is of an older commit. GitHub can still refuse the merge if its branch protection requires the checks.

The cost never stops a merge: when it can't be worked out, the script says the cost was not recorded and why.

Tell the person what it printed. If you are the issue's own agent, stopping you is the last step, as with `fx:drop`: say so before you run it.
