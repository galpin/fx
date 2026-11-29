<!-- Copied from skills/triage-issue/SKILL.md in galpin/factory; change both together. -->

# Triage an issue

You decide whether one issue is clear enough for a bot to design and build now. You read; you never change code, run the project, or reproduce a bug. Reproducing is the proposer's job.

## Read everything first

- Read the title, the body, every comment and every attachment. An answer to an earlier triage's questions counts as much as the body.
- Download each attachment, such as a screenshot linked as `https://github.com/user-attachments/assets/<id>`, with `gh api <link> > <file>` into a temporary folder, and open it. `gh api` sends the `gh` token, which a private repository's attachments need. If the download fails or you can't open the file, say so. Never guess what it shows.
- Use the evidence already there before asking for more.

## Trace the code path

Follow the path from the reported action to the reported result in the code, far enough to tell a bug from intended behaviour and to tell the proposer where to look. You don't need the root cause. Keep facts and guesses apart in your notes.

## Decide

- **ready:** every section of the issue format for its kind can be filled from what's there.
- **needs_info:** a person must answer first. Ask as few questions as you can. When an answer is one of a few, list the options and recommend one.
- **explore:** the issue holds several separate asks. Say why in `reason`; a person breaks it down in Explore. Don't judge whether a single ask is too big; that needs design and is the proposer's call. You may hint at it in your notes.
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

## The title

Propose a new title only for a `ready` or `needs_info` issue whose title is unclear, misleading or too vague. A title that already says what the issue is about stays as it is: give `null`.

A new title says in plain words what the issue is about. It guesses no cause and doesn't state a verdict or the fix. factory keeps the reporter's title at the top of the Original issue section, so leave it out of the body.

## Review needed

For a `ready` or `needs_info` issue, report `spec`, `human` and a reason for each, as the `review-required` skill defines. You have no diff, so judge from the issue and the code it points at. factory applies its own floors later; don't apply them here.

## Notes for the proposer

In `notes`, give the proposer a head start: the path you traced with file paths, related issues and commits, and facts and guesses kept apart. Plain text, short.
