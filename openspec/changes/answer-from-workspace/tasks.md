## 1. Test first

- [x] 1.1 Add `jsdom` and `@testing-library/react` to `ui/package.json` as exact-pinned dev dependencies. In `ui/src/components/Workspace.test.tsx`, with the jsdom environment and `@/lib/api` mocked, render `Workspace` at a question and at a stopped run, driven and failed runs. Expect the answer and Resume cases to fail on the current code.

## 2. Page

- [x] 2.1 `AgentPanel.tsx`: export the question form as `Ask` and render it from `Choices`; the panel is unchanged in look and behaviour.
- [x] 2.2 `Workspace.tsx`: render `Ask` in a capped, scrolling band under the header at a question; add Resume to the header action for a stopped run that has not failed; take `onResume`. `App.tsx`: pass `resume(focused.number)`.

## 3. Checks

- [x] 3.1 `just ui-test`, `npm run typecheck --prefix ui`, `just design-check`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `openspec validate answer-from-workspace --strict` pass.
- [ ] 3.2 Check the workspace at a question in Latte and Mocha in `just ui-gallery` or `fx ui`, with long options, by keyboard.
