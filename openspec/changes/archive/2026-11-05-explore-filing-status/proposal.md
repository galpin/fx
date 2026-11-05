## Why

After File and triage in the Explore workspace nothing stands out: the dialog looks the same, so filing seems not to have happened. `Explore.tsx` also drops the error from `POST .../explore/file`. That call only starts filing, so a filing that stops later is visible only as a small grey line in the chat.

## What Changes

- When a filing ends, the Chat tab shows a status line below the log: "Filed N issues" with a link to each issue filed, and a note that the chat can carry on or be closed.
- When filing stops, or the file request is refused (for example while the explorer is busy), the status line shows why, using the "Filing stopped: …" text or the request's error.
- The workspace stays open. How issues are filed and triaged is unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ui`: The Explore workspace says when a filing finished or failed.

## Impact

- `ui/src/components/Explore.tsx`, `ui/src/components/Explore.test.tsx`, `CHANGELOG.md`. No Rust change and no API change.
