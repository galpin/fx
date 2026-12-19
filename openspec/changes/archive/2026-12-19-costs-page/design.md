## Context

`record_cost` posts the comment at merge, ending `<sub>fx</sub> <!-- fx:cost -->`. No issue carries that marker yet: 0.6.0 hasn't merged anything, and 0.5.0 posted none. So there is no old format to read. `cost <worktree> <approved at> <prices file>` works from the worktree's path alone, so it still works after `fx:merge` removes the worktree, for as long as the agents keep their records.

## Goals / Non-Goals

**Goals:**

- One page with what each merged change cost, and their sum.
- The cost comment as the only source the page reads, so the page is the same on any machine.

**Non-Goals:**

- Open, dropped or failed changes; several repositories; a report on an issue; charts and sorting.
- Reading a cost comment's Markdown table. Its tokens are rounded.

## Decisions

**The JSON goes inside the marker, as a bare array.** `<!-- fx:cost [{"stage":…,"agent":…,"model":…,"in":…,"out":…,"usd":…}] -->`: `jq -c` builds it from `cost`'s lines, with `usd` `null` where the line has no dollars. It is hidden from readers, in the one place a script already looks, and `capture` then `fromjson` reads it back. A fenced block in a `<details>` was the alternative; it adds noise to the comment for no reader. An object with a version field was the other; with no old format and one reader, a later change can add one when it needs it. Model names don't contain `-->`.

**One query.** `gh issue list --state closed --label merged --json number,title,url,closedAt,comments --limit 1000` gives everything the page and the backfill need. The day a change merged is the day its issue closed, since the merge commit's `Fixes #n` closes it.

**Backfill before the page, by calling `record_cost`.** For each listed issue with no marker, `cost "$(worktree n)" "" /dev/null` says, without touching GitHub, whether any records are left. Only then does `record_cost` run, which reads the approval's time and posts. `costs` then lists the issues again and builds the page from comments alone, so a backfilled row is read back the same way as any other. Building rows straight from the records was the alternative; it would be a second path to the same figures.

**The page is one `jq` program.** It sums each issue's entries by stage, escapes titles with `@html`, and prints the whole document with a few lines of inline CSS. A cell whose stage has an unpriced entry shows `>$1.20`, or `?` when nothing in it has a price, as the comment's total does. Tokens stay off the page: the issue asks for cost, and each row links to the comment that has them.

**Opening a file.** `gh` opens only GitHub addresses. `costs` runs `$BROWSER` with the page when it is set, as `gh` does, which also lets the tests name a fake. Otherwise it tries `xdg-open`, then `open`, then Git Bash's `start` with an empty window title and the path through `native`. It prints the path when none works.

**Only a comment from someone with write access counts.** Anyone can comment on a public issue, and the page would otherwise take a stranger's figures. `gh` gives each comment's `authorAssociation`; `costs` reads those that are `OWNER`, `MEMBER` or `COLLABORATOR`, takes the latest, and skips one whose `usd` isn't a number or `null`.

**An issue with no comment and no records is left off.** A row of empty cells for every change merged before fx kept costs would bury the ones that have them. The command prints how many it left off, so a comment that failed to post isn't silent.

## Risks / Trade-offs

- The backfill writes comments on GitHub from a command that reads like a report. The skill and the command's output say which issues it commented on.
- #311's records are deleted about 2026-12-29. The backfill ran from this branch on 2026-12-15, so #311, #314, #315 and #319 have their comments.
- The four 0.5.0 changes have no reviewer marker, so their Review shows under Build. Their totals are right; nothing to do.
- More than 1000 merged issues are cut off. Far away for one repository; `--limit` is one number to raise.
