## 1. Reach the usage

- [x] 1.1 Add `unstable_end_turn_token_usage` to the `agent-client-protocol` features in Cargo.toml, and confirm it builds.
- [x] 1.2 In src/log.rs add `Tokens`, and add `tokens` and `model_id` with `default` and `skip_serializing_if` to `Event::AttemptEnded` and `Cost`. Fix the places that build or match `AttemptEnded` (src/bot.rs, src/change.rs, src/drive.rs). Add a log test that old `costs.jsonl` and `events.jsonl` lines still read with both fields absent. Run `cargo test`.

## 2. Capture it

- [ ] 2.1 Teach examples/fake_agent.rs to answer with per-turn `usage` and a `_claude/model` meta on its usage update, both optional in the script, so a script can omit them.
- [ ] 2.2 In src/acp.rs send the prompt from the connection so the response's `usage` is kept, as in design.md, then drain queued updates before ending the turn. Sum usage over turns into `Reply.tokens`, and keep the last model as `Reply.model_id`. Run `cargo test`.

## 3. Write it

- [ ] 3.1 In src/bot.rs pass tokens and model id from the reply to `AttemptEnded` and `Cost`, and nothing when the agent failed before replying.
- [ ] 3.2 In tests/triage.rs (or a sibling) cover: usage in one turn, usage summed over two turns, usage absent with no `tokens` field and no zeros in the line or the event, and the exact model next to the alias.

## 4. Docs

- [ ] 4.1 Fix the ledger example and the bullets under it in docs/concepts.md: new token names, no `change`, numeric `attempt` and `at`, `model_id`, and a note that the exact model is recorded only when the agent reports it.
- [ ] 4.2 Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` and `openspec validate record-tokens-and-model --strict`.
