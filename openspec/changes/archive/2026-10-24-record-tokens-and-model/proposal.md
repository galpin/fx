## Why

A cost line holds `usd` and a model alias such as `sonnet`. Dollars move with prices and an alias covers several model versions, so the history cannot be compared across a price change or a model upgrade. Token counts and the exact model fix both, and they are the data a cost-prediction model will need. docs/concepts.md also promises a `change` id and a `tokens` shape that the code does not write.

## What Changes

- Each `costs.jsonl` line and each `AttemptEnded` event gains `tokens` with input, output, cache read and cache write, summed over the attempt's turns. The field is left out when the agent reports no usage.
- Each line and event also gains `model_id`, the exact model the agent ran, next to the requested alias. It is read from the `_claude/model` key that `claude-agent-acp` puts on its usage updates, and left out when the agent does not send it.
- The `change` id is not written. It is removed from the ledger example and from the sentence in docs/concepts.md that says lines point back to the log by change and attempt id. Records stay keyed by issue number and attempt.
- The ledger example in docs/concepts.md is corrected to what the code writes: `input`/`output`/`cache_read`/`cache_write`, a numeric `attempt` and a numeric `at`.
- Old lines and events without the new fields still read.
- `agent-client-protocol` gains the `unstable_end_turn_token_usage` feature, and the fake agent can script usage and a model.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `event-log`: the cost ledger and `AttemptEnded` carry tokens and the exact model, and old lines still load.

## Impact

- `Cargo.toml`: one feature on an existing pinned dependency.
- `src/acp.rs`: capture each turn's usage and the model, and sum the usage.
- `src/bot.rs`, `src/log.rs`: carry both onto `AttemptEnded` and `Cost`.
- `src/change.rs`, `src/drive.rs`: only where `AttemptEnded` is built or matched in tests; readers of `usd` such as `fx issues` are unaffected because the new fields are additive.
- `examples/fake_agent.rs`, `tests/triage.rs`, `docs/concepts.md`.
