---
name: new
description: "File an idea the person describes as a GitHub issue in their own words, then triage it. Use when the person asks to file, add, raise or note down an issue, idea, bug or feature."
argument-hint: "<idea>"
allowed-tools: Bash(gh issue create *)
---

# File a new issue

File what the person describes as a GitHub issue, then triage it. Several separate ideas make one issue each. Answer the person in Markdown, with a Markdown table for anything that is a table.

Write it in their words, inventing nothing: a title that says plainly what the issue is about, and a body that says what they want and why, what it is done when, and what is out of scope, as far as they said. Leave gaps as gaps; triage asks for what is missing. Write the body to a temporary file, then:

```bash
gh issue create --title "<title>" --body-file <file>
```

It prints the issue's address, which ends in its number. Then triage it: read `../triage/SKILL.md` beside this skill's folder and follow it. Tell the person the number and the verdict. If it is ready, say they can start it with fx's `go`; if it needs information, ask its questions as triage says.
