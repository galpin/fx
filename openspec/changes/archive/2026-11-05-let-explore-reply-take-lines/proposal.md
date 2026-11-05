## Why

The Explore chat's reply box is a single-line input, so a reply can't hold line breaks and pasted paragraphs are flattened into one line (#207).

## What Changes

- The reply box becomes a textarea that grows with its content up to a limit, then scrolls.
- Enter sends, Shift+Enter inserts a line break, and Enter during IME composition does not send.
- Pasted multi-line text keeps its line breaks. The sent message already shows them in the log.
- Busy, clear-on-success, keep-on-failure and the "Reply" name are unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ui`: the Explore workspace's reply box takes several lines.

## Impact

- `ui/src/components/ExploreChat.tsx`, `ui/src/components/Explore.test.tsx` and `CHANGELOG.md`. No backend or API change.
