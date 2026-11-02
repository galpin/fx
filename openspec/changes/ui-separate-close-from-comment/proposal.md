## Why

In the issue reader the comment form and the Close button sit together with no visual break. A line between them makes Close read as a separate, final action.

## What Changes

- Draw a horizontal separator across the reader's "Description and comments" section, between the comment form and the Close button.
- Show it only when Close shows (open issue, no live change).
- Use the existing border token so it works in Latte and Mocha.

## Impact

- `ui/src/components/Issues.tsx` only. Close behaviour, the dialog, the comment form and focus are unchanged.
