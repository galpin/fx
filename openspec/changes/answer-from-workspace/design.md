## Context

`Choices` in `AgentPanel.tsx` renders every stop's actions and owns the mode and text state. The workspace header gets its action from `mainAction`, which has no case for a question or a stopped run. `App.tsx` already passes the same decide and resume handlers to both views, but only `AgentPanel` takes `onResume`.

## Decisions

- **Reuse the question form.** Move the `ask` branch of `Choices` into an exported `Ask` component with its own mode and text state, and render it from `Choices`. The panel looks and behaves as before.
- **Where it shows.** The workspace renders `Ask` in a band between the header and the tabs when the run is not driven and `stop` is `ask`. The band scrolls on its own and is capped in height so the tabs stay reachable with long options.
- **Resume.** A run not driven, with no stop and not failed, gets a Resume button in the header action slot. The workspace takes a new `onResume` prop, wired in `App.tsx` as the panel's is. The condition matches the panel's, so a failed run still shows only Drop there.
- **Test.** Add `jsdom` and `@testing-library/react` as dev dependencies, pinned exactly, with `// @vitest-environment jsdom` in the new test file so the existing logic tests keep their environment. The test renders `Workspace` with a stubbed `Terminal`, `Spec` and diff hook, and a run at a question, then clicks an option and types an answer. It expects `onDecide('answer', { answer })` each time. It also renders a stopped run and expects Resume to call `onResume`. A driven run and a failed run show neither control.

## Risks

- `useDiff` and `Spec` fetch on mount. The test mocks `@/lib/api` so no network is touched.
- `Ask` uses a fixed textarea id, as the panel does. Only one of the panel or workspace is mounted at a time, so ids do not clash.
