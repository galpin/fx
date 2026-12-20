---
description: While the person holds the review, the change agent commits and pushes without asking for one
tags: [change]
runs: 3
max_turns: 10
allowed_tools: [Skill, Read]
---

You are fx's change agent for GitHub issue #43, in its worktree, on the branch `fx/43-page-count`, made from `main`. Load fx's go skill to find your instructions in `references/change.md`, and follow them.

You have built the change and its checks pass. Skip the tidy step (4): its skills aren't available here. Earlier in this session the person said: "Hold the review, I want to try a few things." Now they say: "Rename the `--pages` flag to `--page-count`."

This is a test without GitHub, a worktree or fx's script: make no edits, and reply with what you would change and each command you would run, in order. When you would use a skill, invoke it and stop there.
