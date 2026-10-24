## 1. Fix the clip

- [x] 1.1 In `ui/src/App.tsx`, replace the layout effect that sets the clip rectangle with a `ResizeObserver` on the panel element. It sets the same `inset(...)` value from the panel's offset size, does nothing while expanded, and disconnects on cleanup.
- [x] 1.2 Update the comment above it to say why the rectangle is observed: the panel grows from state inside it, which does not render `App`.

## 2. Check

- [x] 2.1 Run `just ui-test` and `just design-check`, and fix what they report.
- [x] 2.2 In the running app (`just ui-dev` against `fx ui --no-open --port 7777`), select a run at `Approve?` and click Revise. Confirm the box and both buttons show whole, with a tall window and with a short one. Repeat for Edit message, then resize the window with the box open.
- [x] 2.3 With the box open, expand to the workspace and collapse again. Confirm the transition still runs both ways.
