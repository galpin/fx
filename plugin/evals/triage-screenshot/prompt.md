---
description: Triage tries to download an issue's screenshot with gh api, and when that fails says so without guessing what it shows
tags: [triage-screenshot]
runs: 3
max_turns: 25
allowed_tools: [Skill, Read, Glob, Grep, Write, Bash]
---

Triage issue #40 in this repository. Its title and body, as the reporter wrote them, and it has no comments:

    Title: the build is too noisy

    It's hard to follow what the build is doing:

    ![build](https://github.com/user-attachments/assets/f9b7cdd2-c4d4-43cc-817b-cd02e0978b5c)

This is a test without the issue on GitHub. Don't change anything in this folder or on GitHub. Follow fx's triage skill, but where it would write to the issue, write files in the current folder instead:

- `body.md`: the issue body you would set, original section included;
- `comment.md`: the verdict comment you would post;
- `labels.txt`: the labels the issue would end up with, one per line, as GitHub shows them, such as `fx: ready`.

End your reply with the full text of all three files, each under its name.
