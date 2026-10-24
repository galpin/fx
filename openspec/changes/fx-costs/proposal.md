## Why

The cost ledger at `~/.factory/costs.jsonl` is the only record of what bots spent, and reading it means opening the file or writing `jq`. A person should be able to see the project's spending from `fx`.

## What Changes

- New command `fx costs` prints the current project's attempts grouped by issue, newest last within each issue, with a bold total in US dollars under each issue's attempts, then a last line with the project total in US dollars.
- Each line shows the issue, attempt, stage, role, model, tier, cost, seconds and outcome.
- Estimate lines in the ledger are not spending and appear neither as lines nor in the total.
- With nothing recorded, it prints that there are no costs and exits `0`.
- README gains the command in its table and a section. Nothing the ledger records changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli`: adds the `fx costs` command.

## Impact

- `src/main.rs`: a `Costs` subcommand and its dispatch.
- `src/costs.rs`: new, reads `Log::costs()`, orders and prints.
- `tests/foundation.rs`: a test of the output against a seeded ledger.
- `README.md`: command table row and an `fx costs` section.
