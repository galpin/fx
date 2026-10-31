## 1. Collapse on Approve

- [ ] 1.1 In `ui/src/components/Workspace.tsx`, make the header action handler call `onDecide('approve')` then `onCollapse()` once, not awaiting the decision.
- [ ] 1.2 In `ui/src/components/Workspace.test.tsx`, add a test that clicking Approve calls `onDecide` with `approve` and `onCollapse` once, and that Go on does not call `onCollapse`.
