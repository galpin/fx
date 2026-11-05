## 1. Panel

- [ ] 1.1 Add `DrivenNote` to `AgentPanel.tsx` and return it from `Actions` when `run.driven && run.stop`; keep null when driven without a stop
- [ ] 1.2 Test in `AgentPanel.test.tsx`: driven with ask, approve and merge shows the line and no buttons; driven without a stop shows no line; the buttons return when not driven

## 2. Workspace

- [ ] 2.1 Render `DrivenNote` in the `Workspace.tsx` footer when `run.driven && run.stop`, keeping the footer border and padding
- [ ] 2.2 Test in `Workspace.test.tsx`: driven with a stop shows the line and no action button; driven without a stop shows none; the action returns when not driven
