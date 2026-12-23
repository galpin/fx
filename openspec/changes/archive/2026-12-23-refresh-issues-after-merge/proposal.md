## Why

After a merge, the idle card in a space with no agents keeps listing the merged issue until its once-a-minute timer runs again. The list should drop the issue soon after the merge.

## What Changes

- The idle card also re-runs `fx issues --json` when the shown repository's `costs.json` has a new `updated_at`. Every `fx merge` rewrites `costs.json` after closing the issue, and the title view rereads it every 30 seconds, so the list refreshes within about 30 seconds of a merge.
- The once-a-minute timer stays.

## Capabilities

### Modified Capabilities
- `herdr-layout`: the idle card's list also refreshes when `costs.json` changes.

## Impact

- `plugin/herdr/mods/fx-stack/main.js`: the idle card's refresh trigger.
- `CHANGELOG.md`.
