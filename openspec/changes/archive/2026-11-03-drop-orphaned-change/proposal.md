## Why

A change whose GitHub issue was deleted cannot be dropped, in `fx ui` or with `fx drop`, so it stays in the agent view for good. Drop reads the issue (`gh issue view`) before it acts, and again when it removes the stage labels. Both fail on a deleted issue, and the failure comes before or after the drop is recorded, so the change is never cleanly gone.

## What Changes

- Drop from the web UI no longer reads the issue first; it needs nothing from it.
- When Drop removes the stage labels and the issue no longer exists (GitHub says it "Could not resolve to an Issue"), that step is skipped. Any other failure, such as a network error, still stops Drop with the error.
- A missing worktree already drops cleanly; a test pins that.

## Impact

- `src/drive.rs`: `decide`, `drop_now`.
- `src/gh.rs`: a way to tell a deleted issue from other errors.
- Spec: `change` (fx drop), `ui` (deciding at a stop).
- CHANGELOG: a Fixed line.
