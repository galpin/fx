---
description: Triage writes a clear bug in fx's format, decides spec and human review, and labels it ready
tags: [triage]
runs: 3
max_turns: 25
allowed_tools: [Skill, Read, Glob, Grep, Write]
---

Triage issue #12 in this repository. Its title and body, as the reporter wrote them, and it has no comments:

    Title: reminders go out twice sometimes

    When the server is a bit slow, some people get the same reminder twice. I think it happens when a send
    takes longer than 30 seconds, because the retry job starts while the first send is still going.
    Saw it on version 2.3.1 in production, about 1 in 200 reminders, all on the same day the mail
    provider was slow. Expected: one reminder each time. The logs show two "reminder sent" lines for
    the same reminder id 2 seconds apart.

This is a test without GitHub, so don't run gh or any other command. Follow fx's triage skill, but where it would write to the issue, write files in the current folder instead:

- `body.md`: the issue body you would set, original section included;
- `comment.md`: the verdict comment you would post;
- `labels.txt`: the labels the issue would end up with, one per line, as GitHub shows them, such as `fx: ready`.

End your reply with the full text of all three files, each under its name.
