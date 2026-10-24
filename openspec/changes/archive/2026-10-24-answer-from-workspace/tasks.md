## 1. Test first

- [x] 1.1 Add `jsdom` and `@testing-library/react` to `ui/package.json` as exact-pinned dev dependencies. In `ui/src/components/Workspace.test.tsx`, with the jsdom environment and `@/lib/api` mocked, render `Workspace` at a question and at a stopped run, driven and failed runs.
- [x] 1.2 Cover the Question tab: first and selected at a question, answering with the recommended option, a chosen option and typed text, the header's Answer returning to it, and the tab going away once answered. `ui/src/components/AgentPanel.test.tsx`: Answer opens the workspace.

## 2. Page

- [x] 2.1 `AgentPanel.tsx`: `mainAction` returns Answer at a question; `Ask` becomes the choose-then-answer form; the panel's Answer calls `onExpand`.
- [x] 2.2 `Workspace.tsx`: the Question tab, its default and its follow-the-run rule; the header's Answer selects it and hides while it shows; Resume for a stopped run that has not failed. `App.tsx`: pass `resume(focused.number)`.
- [x] 2.3 `Panels.stories.tsx`: the workspace at a question. `docs/design/README.md`: the workspace's tabs and the panel's Answer.

## 3. Checks

- [x] 3.1 `just ui-test`, `npm run typecheck --prefix ui`, `just design-check`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `openspec validate answer-from-workspace --strict` pass.
- [x] 3.2 Check the workspace at a question in Latte and Mocha in `just ui-gallery`.
