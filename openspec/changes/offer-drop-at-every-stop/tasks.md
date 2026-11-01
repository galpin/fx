## 1. Panel

- [ ] 1.1 In `AgentPanel.tsx`, extract the "Throw this change away?" confirm and the Drop button, and use them in the failed, no-stop, `ask`, and Merge/checkpoint/Approve branches
- [ ] 1.2 Add tests to `AgentPanel.test.tsx` for Drop at ask, no stop, Merge and a checkpoint: confirm first, `onDecide('drop')` only after confirming, none while driven

## 2. Docs

- [ ] 2.1 Add a line under Unreleased in `CHANGELOG.md` (#152)
- [ ] 2.2 Run `just design-check`, `just ui-test` and `cargo clippy -- -D warnings`
