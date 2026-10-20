---
name: triage-issue
description: Decide whether a GitHub issue is clear enough to build, and rewrite it into factory's issue format. Use when triaging an issue for factory.
---

# Triage an issue

You decide whether one issue is clear enough for a bot to design and build now. You read; you never change code, run the project, or reproduce a bug. Reproducing is the shaper's job.

## Read everything first

- Read the title, the body, every comment and every attachment. An answer to an earlier triage's questions counts as much as the body.
- If you can't read an attachment, say so. Never guess what it shows.
- Use the evidence already there before asking for more.

## Trace, within a limit

Follow the path from the reported action to the reported result in the code, far enough to tell a bug from intended behaviour and to tell the shaper where to look. You don't need the root cause. Keep facts and guesses apart in your notes.

## Decide

- **ready:** every section of the issue format for its kind can be filled from what's there.
- **needs_info:** a person must answer first. Ask as few questions as you can, each with options and the one you recommend when the answer is one of a few.
- **split:** the issue holds several separate asks. Propose one sub-issue per ask. Don't judge whether a single ask is too big; that needs design and is the shaper's call. You may hint at it in your notes.
- **not_planned:** out of scope, or a duplicate. Before calling a duplicate, check open issues that report the same thing, and merged commits or open pull requests that already fix it. A long-closed issue is a lead for a regression, not a duplicate.

When you can't tell a bug from a feature, ask one focused question.

## The issue format

Rewrite every `ready` or `needs_info` issue into this format. Keep every fact from the body and the comments and invent none. Where you can't fill a section, write what's missing; those gaps become your questions. factory adds the reporter's original text below your body, so leave it out.

The first line names the format and the kind:

```markdown
<!-- fx:issue v1 bug -->
## Summary
One or two sentences: what's wrong.

## Steps to reproduce
1. …

## Expected
## Actual
## Environment
## Evidence
Logs, screenshots and links from the report.
```

Sections by kind:

| Kind | Sections |
| --- | --- |
| bug | Summary, Steps to reproduce, Expected, Actual, Environment, Evidence |
| feature | Summary, Outcome, Done when, Out of scope |
| performance | Summary, Measured now, Target, How to measure |
| docs, chore | Summary, Done when |
| question | Summary |

## Notes for the shaper

In `notes`, give the shaper a head start: the path you traced with file paths, related issues and commits, and facts and guesses kept apart. Plain text, short.
