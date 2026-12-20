## Why

When Codex runs with `--approve-for-me`, it starts a guardian subagent that judges approval requests. The guardian runs on Codex's `codex-auto-review` model, and LiteLLM's price list has no price for it. So every issue whose Codex agent ran that way shows its dollar total as incomplete, such as `>$0.10`, in `fx:issues`, the merge comment and the `fx:costs` page. The person says the model is free (#328).

## What Changes

- fx prices usage recorded under the model `codex-auto-review` at $0, so it doesn't mark any total as incomplete.
- Its tokens still count, and it keeps its own row, at $0, so the guardian's share of the work stays visible.
- Other models with no price still show as incomplete, as now.
- Cost comments posted before this change keep their figures.

## Capabilities

### Modified Capabilities
- `issue-cost`: `codex-auto-review` is priced at $0 rather than treated as a model the list doesn't have.

## Impact

- `plugin/scripts/cost.sh`: the jq over Codex sessions gives records whose model is `codex-auto-review` a cost of $0, as pi's records carry their own. This covers `fx:issues`, the merge comment and `fx:costs`.
- `tests/fx.test.sh`, `CHANGELOG.md`.
