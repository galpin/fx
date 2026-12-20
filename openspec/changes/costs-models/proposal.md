## Why

The `fx:costs` page shows what each merged change cost but not which models did the work, so the person can't tell why one change cost more than another (#330).

## What Changes

- The page gets a Models column, after Total. Each change's cell names the models its agents used, each once, in alphabetical order and separated by commas, such as `claude-fable-5-2, gpt-6.2-sol`.
- The models come from the JSON in the issue's cost comment, as the page's other figures do. Each entry there already names its model, so fx records nothing new.
- The totals row leaves the Models cell empty.
- Not in this change: a breakdown of dollars by model, models on `fx:issues` or the merge comment, and marking a model with no price, such as `codex-auto-review?`. The page already marks unpriced stages with `?`; marking the model too is a small follow-up if wanted.

## Capabilities

### New Capabilities

### Modified Capabilities
- `issue-cost`: the "fx:costs shows what every merged change cost on one page" requirement adds the Models column.

## Impact

- `costs()` in `plugin/scripts/cost.sh`: one column in its jq program and a CSS rule to left-align it.
- `tests/fx.test.sh`, `CHANGELOG.md`, and the README if it lists the page's columns.
