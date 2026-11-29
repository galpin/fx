---
description: Triage writes a feature with the sections the repository's .fx/triage-issue.md gives
tags: [triage]
runs: 3
max_turns: 25
allowed_tools: [Skill, Read, Glob, Grep, Write]
---

Triage issue #4 in this repository. Its title and body, as the reporter wrote them, and it has no comments:

    Title: export reminders as CSV

    I'd like a button on the reminders page that downloads all my reminders as a CSV file, one row per
    reminder with its title, due date and whether it was sent. Importing CSV isn't needed.

This is a test without GitHub, so don't run gh or any other command. Follow fx's triage skill, but where it would write to the issue, write files in the current folder instead:

- `body.md`: the issue body you would set, original section included;
- `comment.md`: the verdict comment you would post;
- `labels.txt`: the labels the issue would end up with, one per line, as GitHub shows them, such as `fx: ready`.

End your reply with the full text of all three files, each under its name.
