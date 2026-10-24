## 1. Scroll

- [x] 1.1 In `ui/src/App.tsx`, add `flex` to the agent panel wrapper
- [x] 1.2 In `ui/src/components/AgentPanel.tsx`, add `min-h-0` to the aside and drop `h-full` if the aside still fills the wrapper without it

## 2. Merge confirmation

- [x] 2.1 In the `mode === 'merge'` branch of `AgentPanel.tsx`, render the "Merge as one commit?" row before the `pre`

## 3. Verify

- [x] 3.1 Open the panel on a change at `Merge?` with a multi-paragraph message on a short viewport: the row is visible on click and the wheel scrolls to the end of the message
- [x] 3.2 Check the Revise, Edit message and Drop modes scroll on a short viewport, and the panel looks unchanged when its content fits
- [x] 3.3 Run `just ui-test` and `just design-check`
