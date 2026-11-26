---
name: merge
description: "Merge an issue's change as one Conventional Commit, once its latest fx review is clean, and clean up its agents, worktree and branches. Use when the person asks to merge an issue's change."
argument-hint: "[issue]"
allowed-tools: Bash(bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" *), Bash(gh pr view *), Bash(gh pr diff *)
---

# Merge a change

fx's fixed steps are in its script, run as `bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" <action>`. Where `${CLAUDE_PLUGIN_ROOT}` is shown as written rather than filled in, it means this plugin's folder: two levels above this skill's folder. Its errors say what to do next; show them to the person.

Merge only when the person says so. When they name no issue, merge the one whose worktree you are in.

## 1. Write the commit message

Read the issue, the pull request and its diff (`gh pr view <pull request>`, `gh pr diff <pull request>`), and write one [Conventional Commit](https://www.conventionalcommits.org/):

- **Type,** from the issue's kind: a bug is `fix`, an enhancement `feat`, performance `perf`, documentation `docs`, a chore `chore`. A change that only restructures code is `refactor`. One that breaks a public contract adds `!` and a `BREAKING CHANGE:` footer.
- **Scope:** the capability the change's spec deltas touch, when there's one.
- **Subject:** what the change does, in the imperative, in under 72 characters.
- **Body:** why, in a few plain lines. fx adds `Fixes #<issue>` itself.

Show the person the message, and wait for their word.

## 2. Merge

Write the body to a temporary file, then:

```bash
bash "${CLAUDE_PLUGIN_ROOT}/scripts/fx.sh" merge <issue> "<subject>" <file>
```

It refuses unless the latest fx review of the pull request is clean and was of its current commit, and no check on the pull request has failed or is still running. If it refuses, tell the person why, as it says. Otherwise it:

1. archives the change's OpenSpec proposal into the branch, so the whole change stays one commit;
2. squash-merges the pull request with your message, and labels the issue `fx: merged`;
3. stops the issue's agents, and removes its worktree and branches, as `fx:drop` does.

Tell the person what it printed. If you are the issue's own agent, stopping you is the last step, as with `fx:drop`: say so before you run it.
