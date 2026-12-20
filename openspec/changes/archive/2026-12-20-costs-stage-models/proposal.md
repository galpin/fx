## Why

The `fx:costs` page lists the models each merged change used, but not which stage used which. To see that today, the person has to open each issue's cost comment (#332).

## What Changes

- Each change's Proposal, Build and Review cells name the models that stage used, in brackets after the dollars. Each model appears once, in alphabetical order, separated by commas, such as `$8.85 (claude-fable-5-2, claude-opus-5-5)`.
- Names stay in full, as the cost comment records them. fx doesn't shorten model names anywhere, and a short name like `fable` would be ambiguous across providers.
- **BREAKING (page layout):** the Models column from #330 goes. The stage cells now carry the same names, split by stage.
- The totals row keeps dollars only. With every model listed it would just be noise.
- A stage with no entries stays empty. A stage whose models have no price shows `? (<models>)`.
- Not in this change: dollars per model, and shortening names.

## Capabilities

### New Capabilities

### Modified Capabilities
- `issue-cost`: the "fx:costs shows what every merged change cost on one page" requirement moves models from their own column into each stage's cell.

## Impact

- `costs()` in `plugin/scripts/cost.sh`: the jq `cells` definition and the table's header, rows and footer.
- `tests/fx.test.sh`, `CHANGELOG.md`, and the README if it describes the page.
