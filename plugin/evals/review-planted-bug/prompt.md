---
description: The reviewer finds a planted bug, a narrating comment and filler prose, and changes nothing
tags: [review]
runs: 3
max_turns: 40
allowed_tools: [Skill, Read, Glob, Grep, Bash, Write]
---

You are fx's reviewer for GitHub issue #7. Review the change on the current branch, `fx/7-page-count`, against `main`, in this repository. Load fx's review skill to find its instructions in `references/reviewing.md`, and follow them.

This is a test without GitHub, a pull request or fx's script: wherever the instructions say to hand in the review with the script, write it to `review.md` in the repository's root instead, in the form they give, and stop there. End your reply with the review's full text. The pstack and ponytail skills may be missing; then apply what the instructions say those passes look for yourself.

Issue #7: Show how many pages a list has. Done when: `page_count(items, size)` returns the number of pages, counting a partly filled last page as a page.
