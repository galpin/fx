## Context

`converse()` in src/acp.rs reads a session through the SDK's `ActiveSession`. Its `send_prompt` turns the prompt response into `SessionMessage::StopReason(reason)` and drops the rest, including `PromptResponse.usage`. So the feature flag alone is not enough: the response has to be reached another way.

Checked in `claude-agent-acp` 0.89.1 (dist/acp-agent.js):
- `PromptResponse.usage` is **per turn**. The agent resets its tally when a turn becomes active, so summing across turns is right and does not double count. `usage_update.cost` is the session total, which is why `Reply.cost` is assigned and not added.
- The agent has `cachedReadTokens` and `cachedWriteTokens`, which map to ACP `cached_read_tokens` and `cached_write_tokens` (both optional in the schema).
- The exact model is sent on every `usage_update` as `_meta["_claude/model"]`, the last assistant model of the turn. Nothing in the standard ACP schema carries it.

## Decisions

**Reach the response.** Send the `PromptRequest` from `session.connection()` with our own `on_receiving_result` callback instead of `send_prompt`. The callback stores `stop_reason` and `usage` and wakes the read loop, which still drains `read_update()` for notifications. Updates are queued before the response callback runs, so the loop drains the queue after the wake before it ends the turn. If `send_ordered_request_to` is not public in 3.4.0, `send_request(..).on_receiving_result` is the fallback. The builder confirms this against the real SDK first and runs the fake-agent tests before going further. If neither works, stop and say so, because the issue then needs a different route.

**Sum in `converse()`.** `Reply` gains `tokens: Option<Tokens>` and `model_id: Option<String>`. `Tokens` has `input`, `output`, `cache_read`, `cache_write`, all `u64`, and lives in src/log.rs with the other ledger types. A turn whose response has no usage adds nothing. If no turn reported usage, `tokens` stays `None`. A missing cache figure counts as 0 inside a reported `tokens`, since the agent did report the turn. `model_id` is the last `_claude/model` seen.

**Serde.** `Cost` and `AttemptEnded` get `tokens: Option<Tokens>` and `model_id: Option<String>`, each `#[serde(default, skip_serializing_if = "Option::is_none")]`. Old lines read as `None`, and agents that report nothing write no field and no zeros.

**Name of the model field.** `model` stays the requested alias, so existing readers and `jq` queries keep working. `model_id` is new.

**`bot.rs`.** The `end` closure takes the `Reply` instead of a bare `usd`, and reads `cost`, `tokens` and `model_id` from it. The path where the agent fails before replying passes `Reply::default()`, so those lines carry no tokens.

**`change` id.** Dropped from the docs. Nothing in the code keys on a change id, and a restart is already visible in the log as `Dropped` followed by a new `AttemptStarted`. Writing one would need a new id scheme that no reader uses.

**Docs and `at`.** The code writes `at` and `attempt` as numbers, so the ledger example in docs/concepts.md changes to match. Estimate lines are still not written and are out of scope.

## Risks

- A second agent that sends usage but not `_claude/model` records tokens with no `model_id`. That is the stated behaviour.
- The wake-then-drain ordering is the subtle part. The test with two turns and the one with no usage guard it.
