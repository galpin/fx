## Why

Factory has no way to remove an issue a person no longer wants. They must leave GitHub to close it.

## What Changes

- `fx remove <issue>` asks for confirmation, then closes the issue on GitHub as not planned and says so.
- `DELETE /api/issues/{n}` does the same for the web UI, which shows a Remove control with an inline confirmation in the issue reader.
- Both refuse when the issue has a live change, telling the person to run `fx drop <n>` first. Neither drops a change nor deletes the issue.
- A queued issue loses its phase label as it is closed, so reopening it does not requeue it.
- A removed issue leaves the open list and shows in `fx issues --closed`; no change is needed there.

## Impact

- Specs: `cli`, `ui`, `github`.
- Code: `src/gh.rs` (`close`), `src/drive.rs` or a small `remove` function, `src/main.rs`, `src/api.rs`, `examples/fake_gh.rs`, `ui/src/components/Issues.tsx`, `ui/src/App.tsx`, Ladle stories, tests.
