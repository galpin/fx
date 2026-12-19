## Why

fx records what a change cost on its own issue, at merge. Nothing adds the issues up, so the person can't see what the repository's merged changes cost together without opening each one. The four changes fx 0.5.0 merged (#311, #314, #315, #319) have no cost comment at all, and Claude Code deletes their session records after 30 days: #311's go on about 2026-12-29.

## What Changes

- A new command, `fx:costs`, writes an HTML page for this repository and opens it in the browser. The page is one table: a row for each merged change with the day it merged, the issue's number and title linked to the issue, its cost for Proposal, Build and Review, and its total. The last row gives the totals.
- The page reads each change's cost from the cost comment on its issue, and from nowhere else.
- The cost comment gains the exact figures for a script to read, as JSON inside its marker: `<!-- fx:cost [{"stage":"Build","agent":"Claude Code","model":"claude-fable-5-2","in":1310400,"out":52100,"usd":4.12}] -->`, one entry for each row of the table. `usd` is `null` for a model fx has no price for. The table people read stays as it is.
- Backfill: when `fx:costs` meets a merged issue with no cost comment whose agents' session records are still on disk, it posts the comment `fx:merge` would have posted, then includes the change. It checks for the marker first, so running it twice posts once.
- A merged issue with neither a cost comment nor session records is left off the page. The command says how many it left off.
- The page is written to `<FX_HOME>/<owner>__<repo>/costs.html`, outside the repository.
- `fx:costs` needs `jq` and stops with how to install it when it's missing.

Not in this change: open, dropped and failed changes; more than one repository; writing the report to an issue; charts and sorting.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `issue-cost`: the cost comment carries its figures as JSON in its marker; a page of every merged change's cost and the backfill are new requirements.

## Impact

- `plugin/scripts/cost.sh`: the marker's JSON in `record_cost`; a new `costs` function for the backfill and the page.
- `plugin/scripts/fx.sh`: the `costs` command, its usage line, and opening a file in the browser.
- `plugin/skills/costs/SKILL.md` and `plugin/evals/trigger-costs/`, new.
- `tests/fx.test.sh` and `tests/fakes/gh`, which must list closed issues with their comments.
- `README.md`, `CHANGELOG.md`, `tests/sandbox/README.md`.
- GitHub: the backfill writes one comment on each merged issue that lacks one.
