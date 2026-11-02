## Why

The issue detail screen shows `#<number>` as plain text, so a reader who wants the issue on GitHub has to search for it by number. The agent panel and Explore headers already link the number.

## What Changes

- On the issue detail screen (the Reader), the `#<number>` in the header line links to the issue's `url` and opens in a new tab.
- The Issues list rows, the Spec tab, the expanded workspace, the repo link and pull request links stay as they are.

## Capabilities

### Modified Capabilities
- `ui`: the issue reader's header links the issue number to GitHub.

## Impact

- `ui/src/components/Issues.tsx` (Reader header line) and `ui/src/components/Issues.test.tsx`.
