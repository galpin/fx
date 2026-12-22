## Why

A herdr cost widget above the active agents should show today's cost, the total, a 14-day sparkline of merged cost, and the build and review cost, and it should update on every merge. fx only writes these figures as an HTML page, so no program can read them (#337).

## What Changes

- `fx:costs` writes `costs.json` beside `costs.html`, from the same cost comments. It holds when it was written, the path of `fx.sh`, the repository, and one row per merged issue on the page: its number, title, when it merged, its dollars for Proposal, Build and Review and in total, and whether any model had no price.
- `fx:merge` writes both files again from GitHub after it records the issue's cost, without opening the browser. If that fails, the merge still completes.
- `fx costs --live` prints the cost so far of each issue that has a worktree, as JSON, and writes and opens nothing.
- Not in this change: the widget itself, which lives in the herdr config.

## Capabilities

### New Capabilities

### Modified Capabilities
- `issue-cost`: `fx:costs` also writes `costs.json`, `fx:merge` rewrites both files, and `fx costs --live` prints the cost of work in progress.

## Impact

- `plugin/scripts/cost.sh`: `costs()` splits into writing the files and opening the page, `issue_costs` gains a JSON form for `--live`.
- `plugin/scripts/fx.sh`: `merge()` rewrites the files after `record_cost`, and the `costs` command accepts `--live`.
- `plugin/skills/costs/SKILL.md`, `README.md`, `CHANGELOG.md`, `tests/fx.test.sh`.
