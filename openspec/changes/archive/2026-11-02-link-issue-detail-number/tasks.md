## 1. Reader link

- [x] 1.1 In `ui/src/components/Issues.tsx`, render the header line's `#{issue.number}` as an `<a>` to `issue.url` with `target="_blank"`, `rel="noreferrer"`, `title={`Open issue #${issue.number}`}` and the classes used by `PanelHeader` in `AgentPanel.tsx`
- [x] 1.2 In `ui/src/components/Issues.test.tsx`, add a test that the reader's `#<number>` link has the issue's `url` as `href` and `target="_blank"`
- [x] 1.3 Run the ui tests, typecheck and lint
