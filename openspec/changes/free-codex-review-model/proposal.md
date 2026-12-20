## Why

When Codex runs with `--approve-for-me`, it starts a guardian subagent that judges approval requests. The guardian runs on Codex's `codex-auto-review` model, and LiteLLM's price list has no price for it. So every issue whose Codex agent ran that way shows its dollar total as incomplete, such as `>$0.10`, in `fx:issues`, the merge comment and the `fx:costs` page. The person says the model is free (#328).

## What Changes

- fx leaves usage recorded under the model `codex-auto-review` out of an issue's cost. It gets no row and doesn't mark any total as incomplete.
- Its tokens are left out too. Pricing it at $0 would keep them, but the person asked for it to be excluded.
- Other models with no price still show as incomplete, as now.
- Cost comments posted before this change keep their figures.

## Capabilities

### Modified Capabilities
- `issue-cost`: an exception to "a model the list doesn't have marks the total incomplete", for `codex-auto-review`.

## Impact

- `plugin/scripts/cost.sh`: the jq over Codex sessions drops `token_usage_record` lines whose model is `codex-auto-review`. This covers `fx:issues`, the merge comment and `fx:costs`.
- `tests/fx.test.sh`, `CHANGELOG.md`.
