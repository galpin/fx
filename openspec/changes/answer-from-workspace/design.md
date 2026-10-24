## Context

`Choices` in `AgentPanel.tsx` renders every stop's actions. The workspace header gets its action from `mainAction`, which had no case for a question or a stopped run. `App.tsx` passes the same decide and resume handlers to both views. The workspace is keyed by issue number, so it mounts fresh for each change.

## Decisions

- **Answer is the change's main action at a question.** `mainAction` returns Answer for `stop: ask`. In the workspace header it selects the Question tab; in the panel it calls `onExpand`, so the workspace opens and, mounting at a question, starts on that tab.
- **A Question tab, first.** The workspace's tabs are Question, Spec, Changes, Terminal while the run is not driven and `stop` is `ask`, and Spec, Changes, Terminal otherwise. The Question tab carries a signal dot. The selected tab starts as Question at a question and Spec otherwise. When the run starts or stops asking while the workspace is open, the tab follows: a new question selects Question, and an answered one moves from Question to Spec, adjusted during render rather than in an effect. The header hides its action while the Question tab shows, so there is one Answer button on screen.
- **Choose, then answer.** `Ask` shows the question in body text, the options as native radio inputs styled as rows with the recommended one checked, a labelled textarea, and one primary Answer button. Unchosen rows have an `--input` border on the background colour and a radio ring in muted foreground; the chosen row takes the selection treatment, muted fill and foreground outline. Typing clears the choice; choosing clears the text. Answer sends the typed text when there is any, else the choice, and `Cmd`/`Ctrl` + `Enter` sends from the textarea. The form sits in the reader's centred 680px column.
- **Resume.** A run not driven, with no stop and not failed, gets a Resume button in the header action slot, as before.
- **Test.** `jsdom` and `@testing-library/react` are dev dependencies, pinned exactly, with `// @vitest-environment jsdom` in each page test file. The workspace test checks the tab order and default, answering with the recommended option, a chosen option and typed text, the header's Answer returning to the tab, the tab going away once answered, Resume, and that driven and failed runs show neither. The panel test checks that Answer opens the workspace and sends nothing.

## Risks

- `useDiff` and `Spec` fetch on mount. The tests mock `@/lib/api` so no network is touched.
- Tabs shift when the Question tab comes and goes. It only happens alongside a change in the run's status.
