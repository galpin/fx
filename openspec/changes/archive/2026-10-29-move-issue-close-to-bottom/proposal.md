## Why

The reader's header holds Remove next to the main actions, and its confirmation is a row that pushes the page down. GitHub calls this action Close, and it belongs at the bottom, away from Queue and Triage. A modal makes the confirmation hard to miss.

## What Changes

- The Remove button leaves the header action row of the issue reader and returns as **Close** at the bottom of the reader, after the description, comments and comment box. It shows on the same issues as before: open issues with no live change.
- Close opens a modal dialog saying the issue closes on GitHub as not planned, with Cancel and Close actions. Confirming closes the issue as before. Cancel, Esc or a click on the backdrop leaves it open.
- The inline confirmation row is removed.
- Not changed: Remove from queue, the `fx remove` command, the `DELETE /api/issues/{n}` route and what closing does on GitHub.

## Impact

- `ui/src/components/Issues.tsx` (`Reader`): move the button, replace the inline row with a dialog built in place, like the Add and Terminal dialogs.
- `ui/src/components/Issues.test.tsx`: rewrite the remove-flow tests.
- `openspec/specs/ui`: the "Remove an issue from the reader" requirement.
- The Ladle stories only pass `onRemove` and need no change; the design prototype does not show the button.
